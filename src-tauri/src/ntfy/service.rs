use std::collections::HashMap;
use std::mem::take;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use futures_util::StreamExt;
use reqwest::Client;
use reqwest::header::RETRY_AFTER;
use serde_json::from_slice;
use tauri::async_runtime::{JoinHandle, spawn};
use tauri::{AppHandle, Emitter, Manager};
use tokio::select;
use tokio::sync::{Mutex as AsyncMutex, watch};
use tokio::time::{sleep, timeout};
use uuid::Uuid;

use super::http;
use super::models::{ConnectionStatus, Credentials, Message, Server, Topic};
use super::notifications;
use crate::db::{DbState, repo::ntfy as repository, run};

const MAX_FRAME_BYTES: usize = 1024 * 1024;

pub struct Worker {
    stop: watch::Sender<bool>,
    task: JoinHandle<()>,
}

pub struct ServiceState {
    pub client: Client,
    pub gate: AsyncMutex<()>,
    workers: AsyncMutex<Vec<Worker>>,
    statuses: Mutex<HashMap<String, ConnectionStatus>>,
    muted: Mutex<HashMap<String, bool>>,
}

impl ServiceState {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            client: http::client()?,
            gate: AsyncMutex::new(()),
            workers: AsyncMutex::new(Vec::new()),
            statuses: Mutex::new(HashMap::new()),
            muted: Mutex::new(HashMap::new()),
        })
    }

    pub fn is_muted(&self, topic_id: &str) -> bool {
        self.muted
            .lock()
            .ok()
            .and_then(|muted| muted.get(topic_id).copied())
            .unwrap_or(false)
    }

    pub fn set_muted(&self, topic_id: &str, muted: bool) {
        if let Ok(mut topics) = self.muted.lock() {
            topics.insert(topic_id.to_string(), muted);
        }
    }

    pub fn statuses(&self) -> Vec<ConnectionStatus> {
        self.statuses
            .lock()
            .map(|statuses| statuses.values().cloned().collect())
            .unwrap_or_default()
    }
}

pub async fn stop(app: &AppHandle) {
    let workers = take(&mut *app.state::<ServiceState>().workers.lock().await);

    for worker in &workers {
        let _ = worker.stop.send(true);
    }

    for worker in workers {
        let _ = worker.task.await;
    }

    if let Ok(mut statuses) = app.state::<ServiceState>().statuses.lock() {
        statuses.clear();
    }
}

pub async fn start(app: &AppHandle) -> Result<(), String> {
    let (servers, topics) = run(app.state::<DbState>(), |connection| {
        Ok((
            repository::servers(connection)?,
            repository::topics(connection)?,
        ))
    })
    .await?;

    if let Ok(mut muted) = app.state::<ServiceState>().muted.lock() {
        *muted = topics
            .iter()
            .map(|topic| (topic.id.clone(), topic.muted))
            .collect();
    }

    for server in servers.into_iter().filter(|server| server.enabled) {
        let topics: Vec<_> = topics
            .iter()
            .filter(|topic| topic.server_id == server.id)
            .cloned()
            .collect();

        if topics.is_empty() {
            continue;
        }

        let id = server.id.clone();

        let credentials = run(app.state::<DbState>(), move |connection| {
            repository::credentials(connection, &id)
        })
        .await?;

        let (stop, receiver) = watch::channel(false);
        let handle = app.clone();

        let task = spawn(async move {
            worker(&handle, server, credentials, topics, receiver).await;
        });

        app.state::<ServiceState>()
            .workers
            .lock()
            .await
            .push(Worker { stop, task });
    }

    Ok(())
}

pub async fn restart(app: &AppHandle) -> Result<(), String> {
    stop(app).await;

    start(app).await
}

fn status(app: &AppHandle, topics: &[Topic], state: &str, detail: Option<String>) {
    if let Ok(mut statuses) = app.state::<ServiceState>().statuses.lock() {
        for topic in topics {
            let value = ConnectionStatus {
                topic_id: topic.id.clone(),
                state: state.to_string(),
                detail: detail.clone(),
            };

            statuses.insert(topic.id.clone(), value.clone());

            let _ = app.emit("ntfy:connection", value);
        }
    }
}

async fn worker(
    app: &AppHandle,
    server: Server,
    credentials: Credentials,
    topics: Vec<Topic>,
    mut stop: watch::Receiver<bool>,
) {
    let mut delay = 1u64;

    loop {
        if *stop.borrow() {
            break;
        }

        status(app, &topics, "connecting", None);

        let connected_at = Instant::now();
        let mut requested_delay = None;

        let result = stream(
            app,
            &server,
            &credentials,
            &topics,
            &mut stop,
            &mut requested_delay,
        )
        .await;

        if *stop.borrow() {
            break;
        }

        if connected_at.elapsed() >= Duration::from_secs(60) {
            delay = 1;
        }

        status(
            app,
            &topics,
            "reconnecting",
            Some(
                result
                    .err()
                    .unwrap_or_else(|| "Connection closed. Reconnecting.".to_string()),
            ),
        );

        let jitter = u64::from(Uuid::new_v4().as_bytes()[0]) * 4;

        select! {
            biased;

            _ = stop.changed() => break,

            _ = sleep(Duration::from_millis(
                requested_delay.unwrap_or(delay).max(delay) * 1000 + jitter,
            )) => {},
        }

        delay = (delay * 2).min(120);
    }

    status(app, &topics, "stopped", None);
}

async fn stream(
    app: &AppHandle,
    server: &Server,
    credentials: &Credentials,
    initial_topics: &[Topic],
    stop: &mut watch::Receiver<bool>,
    retry_delay: &mut Option<u64>,
) -> Result<(), String> {
    let server_id = server.id.clone();

    let topics = run(app.state::<DbState>(), move |connection| {
        Ok(repository::topics(connection)?
            .into_iter()
            .filter(|topic| topic.server_id == server_id)
            .collect::<Vec<_>>())
    })
    .await?;

    let since = topics
        .iter()
        .map(|topic| topic.cursor_time.unwrap_or(topic.subscribed_at))
        .min()
        .unwrap_or_else(|| Utc::now().timestamp())
        .saturating_sub(1);

    let names = topics
        .iter()
        .map(|topic| topic.topic.as_str())
        .collect::<Vec<_>>()
        .join(",");

    let mut url = http::endpoint(&server.url, &format!("{names}/json"))?;

    url.query_pairs_mut()
        .append_pair("since", &since.to_string());

    let client = app.state::<ServiceState>().client.clone();

    let response = select! {
        biased;

        _ = stop.changed() => return Ok(()),

        response = http::send(
            http::authenticate(client.get(url), credentials)?
        ) => response?,
    };

    if !response.status().is_success() {
        if response.status().as_u16() == 429 || response.status().as_u16() == 503 {
            let retry = response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|header| header.to_str().ok())
                .and_then(|value| {
                    value.parse::<u64>().ok().or_else(|| {
                        DateTime::parse_from_rfc2822(value).ok().map(|date| {
                            date.timestamp()
                                .saturating_sub(Utc::now().timestamp())
                                .max(1) as u64
                        })
                    })
                })
                .unwrap_or(60)
                .clamp(1, 86400);

            *retry_delay = Some(retry);
        }

        return Err(http::status_error(response.status()));
    }

    let live_after = Utc::now().timestamp();

    let truncated = response
        .headers()
        .get("X-Messages-Truncated")
        .is_some_and(|value| value == "1");

    status(
        app,
        initial_topics,
        "connected",
        if truncated {
            Some("The server truncated its cached history. Some older notifications are unavailable.".to_string())
        } else {
            None
        },
    );

    let mut bytes = response.bytes_stream();
    let mut pending = Vec::new();

    loop {
        let chunk = select! {
            biased;

            _ = stop.changed() => return Ok(()),

            result = timeout(Duration::from_secs(90), bytes.next()) => {
                result.map_err(|_| "No keepalive received. Reconnecting.".to_string())?
            },
        };

        let Some(chunk) = chunk else {
            break;
        };

        let chunk = chunk.map_err(|_| "The notification stream was interrupted".to_string())?;

        for byte in chunk {
            if *stop.borrow() {
                return Ok(());
            }

            if byte == b'\n' {
                if !pending.is_empty() {
                    let message: Message = from_slice(&pending)
                        .map_err(|_| "The ntfy stream contains an invalid message".to_string())?;

                    pending.clear();

                    if matches!(
                        message.event.as_str(),
                        "message" | "message_clear" | "message_delete"
                    ) && let Some(topic) =
                        topics.iter().find(|topic| topic.topic == message.topic)
                    {
                        if message.id.is_empty() || message.time < topic.subscribed_at {
                            continue;
                        }

                        notifications::process_notification(
                            app,
                            topic,
                            &message,
                            message.time > live_after,
                        )
                        .await?;
                    }
                }
            } else {
                if pending.len() >= MAX_FRAME_BYTES {
                    return Err("The ntfy stream exceeded the message size limit".to_string());
                }

                pending.push(byte);
            }
        }
    }

    Err("The ntfy stream ended. Reconnecting.".to_string())
}
