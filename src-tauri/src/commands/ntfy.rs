use std::path::Path;
use std::time::Duration;

use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::header::HeaderValue;
use rusqlite::{Result as SqliteResult, params};
use sanitize_filename::sanitize;
use serde_json::json;
use tauri::{AppHandle, Emitter, Manager, command};
use tauri_plugin_opener::OpenerExt;
use url::Url;
use zeroize::Zeroizing;

use crate::db::models::NtfyPreferences;
use crate::db::{DbState, repo::ntfy as repository, run};
use crate::ntfy::http;
use crate::ntfy::models::*;
use crate::ntfy::service::{self, ServiceState};
use crate::ntfy::validation::validate_display;
use crate::windows::main::show_main_window;

const MAX_ATTACHMENT_BYTES: usize = 15 * 1024 * 1024;

#[command]
pub async fn ntfy_snapshot(app: AppHandle) -> Result<Snapshot, String> {
    let (servers, topics) = run(app.state::<DbState>(), |connection| {
        let servers = repository::servers(connection)?;
        let topics = repository::topics(connection)?;

        Ok((servers, topics))
    })
    .await?;

    Ok(Snapshot {
        servers,
        topics,
        statuses: app.state::<ServiceState>().statuses(),
        encrypted: true,
    })
}

#[command]
pub async fn ntfy_reorder_servers(app: AppHandle, ids: Vec<String>) -> Result<(), String> {
    run(app.state::<DbState>(), move |connection| {
        repository::reorder_servers(connection, &ids)
    })
    .await?;

    let _ = app.emit("ntfy:changed", "latest");

    Ok(())
}

#[command]
pub async fn ntfy_reorder_topics(
    app: AppHandle,
    server_id: String,
    ids: Vec<String>,
) -> Result<(), String> {
    run(app.state::<DbState>(), move |connection| {
        repository::reorder_topics(connection, &server_id, &ids)
    })
    .await?;

    let _ = app.emit("ntfy:changed", "latest");

    Ok(())
}

#[command]
pub async fn ntfy_save_server(app: AppHandle, mut input: ServerInput) -> Result<(), String> {
    let state = app.state::<ServiceState>();

    let _gate = state.gate.lock().await;

    input.name = input.name.trim().to_string();
    input.url = http::validate_server(&input.url)?;

    if input.name.is_empty() || input.name.len() > 100 {
        return Err("Server name must contain 1 to 100 characters".to_string());
    }

    if input.username.contains(':') || input.username.chars().any(char::is_control) {
        return Err("The username contains invalid characters".to_string());
    }

    if !matches!(input.auth_kind.as_str(), "none" | "basic" | "token") {
        return Err("Choose a valid authentication method".to_string());
    }

    let secret = if let Some(secret) = input.secret.as_ref() {
        Zeroizing::new(secret.clone())
    } else if let Some(id) = input.id.clone() {
        let existing = run(app.state::<DbState>(), move |connection| {
            repository::credentials(connection, &id)
        })
        .await?;

        if existing.auth_kind != input.auth_kind || existing.username != input.username {
            return Err(
                "Enter credentials for the new authentication method or username".to_string(),
            );
        }

        Zeroizing::new(existing.secret.clone())
    } else {
        Zeroizing::new(String::new())
    };

    if input.auth_kind != "none" && secret.is_empty() {
        return Err("A password or access token is required".to_string());
    }

    if input.auth_kind == "basic" && input.username.is_empty() {
        return Err("A username is required".to_string());
    }

    if input.auth_kind == "none" {
        input.username.clear();
    }

    let credentials = Credentials {
        auth_kind: input.auth_kind.clone(),
        username: input.username.clone(),
        secret: if input.auth_kind == "none" {
            String::new()
        } else {
            secret.to_string()
        },
    };

    http::verify_account(&state.client, &input.url, &credentials).await?;

    service::stop(&app).await;

    let result = run(app.state::<DbState>(), move |connection| {
        repository::save_server(connection, &input, &credentials.secret)
    })
    .await;

    let restart = service::start(&app).await;

    result?;
    restart?;

    let _ = app.emit("ntfy:changed", "reset");

    Ok(())
}

#[command]
pub async fn ntfy_remove_server(app: AppHandle, id: String) -> Result<(), String> {
    let state = app.state::<ServiceState>();

    let _gate = state.gate.lock().await;

    service::stop(&app).await;

    let result = run(app.state::<DbState>(), move |connection| {
        let sql = "
            DELETE FROM ntfy_servers
            WHERE id = ?1
        ";

        connection
            .execute(sql, [id])
            .map_err(|error| error.to_string())?;

        Ok(())
    })
    .await;

    let restart = service::start(&app).await;

    result?;
    restart?;

    let _ = app.emit("ntfy:changed", "reset");

    Ok(())
}

#[command]
pub async fn ntfy_topic_display(app: AppHandle) -> Result<Vec<TopicDisplay>, String> {
    run(app.state::<DbState>(), |connection| {
        let mut statement = connection
            .prepare(
                "SELECT t.id, COALESCE(d.display_name, ''), COALESCE(d.icon, 'bell')
                 FROM ntfy_topics t
                 LEFT JOIN ntfy_topic_display d ON d.topic_id = t.id",
            )
            .map_err(|error| error.to_string())?;

        let rows = statement
            .query_map([], |row| {
                Ok(TopicDisplay {
                    topic_id: row.get(0)?,
                    display_name: row.get(1)?,
                    icon: row.get(2)?,
                })
            })
            .map_err(|error| error.to_string())?;

        rows.collect::<SqliteResult<Vec<_>>>()
            .map_err(|error| error.to_string())
    })
    .await
}

#[command]
pub async fn ntfy_update_display(
    app: AppHandle,
    id: String,
    display_name: String,
    icon: String,
) -> Result<(), String> {
    let (display_name, icon) = validate_display(&display_name, &icon)?;

    run(app.state::<DbState>(), move |connection| {
        let changed = connection
            .execute(
                "INSERT INTO ntfy_topic_display (topic_id, display_name, icon)
                 SELECT id, ?2, ?3 FROM ntfy_topics WHERE id = ?1
                 ON CONFLICT(topic_id) DO UPDATE SET
                   display_name = excluded.display_name,
                   icon = excluded.icon",
                params![id, display_name, icon],
            )
            .map_err(|error| error.to_string())?;

        if changed == 0 {
            return Err("Topic not found".to_string());
        }

        Ok(())
    })
    .await?;

    let _ = app.emit("ntfy:changed", ());

    Ok(())
}

#[command]
pub async fn ntfy_subscribe(
    app: AppHandle,
    server_id: String,
    topic: String,
    display_name: Option<String>,
    icon: Option<String>,
) -> Result<(), String> {
    let topic = http::validate_topic(&topic)?;

    let (display_name, icon) = validate_display(
        display_name.as_deref().unwrap_or(""),
        icon.as_deref().unwrap_or("bell"),
    )?;

    let state = app.state::<ServiceState>();

    let _gate = state.gate.lock().await;

    let id = server_id.clone();

    let (server, credentials) = run(app.state::<DbState>(), move |connection| {
        let server = repository::server(connection, &id)?;
        let credentials = repository::credentials(connection, &id)?;

        Ok((server, credentials))
    })
    .await?;

    if !server.enabled {
        return Err("Sign in to this server before subscribing".to_string());
    }

    let subscribed_at =
        http::verify_topic(&state.client, &server.url, &topic, &credentials).await?;

    service::stop(&app).await;

    let result = run(app.state::<DbState>(), move |connection| {
        repository::subscribe(connection, &server_id, &topic, subscribed_at)?;

        connection
            .execute(
                "INSERT INTO ntfy_topic_display (topic_id, display_name, icon)
                 SELECT id, ?3, ?4 FROM ntfy_topics WHERE server_id = ?1 AND topic = ?2",
                params![server_id, topic, display_name, icon],
            )
            .map_err(|error| error.to_string())?;

        Ok(())
    })
    .await;

    let restart = service::start(&app).await;

    result?;
    restart?;

    let _ = app.emit("ntfy:changed", "reset");

    Ok(())
}

#[command]
pub async fn ntfy_update_topic(
    app: AppHandle,
    id: String,
    muted: bool,
    remove: bool,
) -> Result<(), String> {
    let state = app.state::<ServiceState>();

    let _gate = state.gate.lock().await;

    if !remove {
        let topic_id = id.clone();

        run(app.state::<DbState>(), move |connection| {
            let affected = connection
                .execute(
                    "UPDATE ntfy_topics SET muted=?2 WHERE id=?1",
                    params![topic_id, muted],
                )
                .map_err(|error| error.to_string())?;

            if affected == 0 {
                return Err("Topic not found".to_string());
            }

            Ok(())
        })
        .await?;

        state.set_muted(&id, muted);
    } else {
        service::stop(&app).await;

        let result = run(app.state::<DbState>(), move |connection| {
            let affected = connection
                .execute("DELETE FROM ntfy_topics WHERE id=?1", [&id])
                .map_err(|error| error.to_string())?;

            if affected == 0 {
                return Err("Topic not found".to_string());
            }

            Ok(())
        })
        .await;

        let restart = service::start(&app).await;

        result?;
        restart?;
    }

    let _ = app.emit("ntfy:changed", "reset");

    Ok(())
}

#[command]
pub async fn ntfy_messages(
    app: AppHandle,
    query: MessageQuery,
) -> Result<Vec<StoredMessage>, String> {
    if query.search.len() > 1000 {
        return Err("Search text is too long".to_string());
    }

    run(app.state::<DbState>(), move |connection| {
        repository::messages(connection, &query)
    })
    .await
}

#[command]
pub async fn ntfy_message_action(
    app: AppHandle,
    row_id: Option<i64>,
    topic_id: Option<String>,
    delete: bool,
) -> Result<(), String> {
    run(app.state::<DbState>(), move |connection| {
        let sql = if delete {
            "
                DELETE FROM ntfy_messages
                WHERE (?1 IS NULL OR row_id = ?1)
                  AND (?2 IS NULL OR topic_id = ?2)
            "
        } else {
            "
                UPDATE ntfy_messages
                SET is_read = 1
                WHERE (?1 IS NULL OR row_id = ?1)
                  AND (?2 IS NULL OR topic_id = ?2)
            "
        };

        connection
            .execute(sql, params![row_id, topic_id])
            .map_err(|error| error.to_string())?;

        Ok(())
    })
    .await?;

    let _ = app.emit("ntfy:changed", "reset");

    Ok(())
}

fn ntfy_header(value: &str) -> Result<HeaderValue, String> {
    if value.is_ascii() && !value.chars().any(char::is_control) {
        return HeaderValue::from_str(value)
            .map_err(|_| "Invalid notification metadata".to_string());
    }

    if value
        .chars()
        .any(|ch| ch.is_control() && ch != '\n' && ch != '\r' && ch != '\t')
    {
        return Err("Notification text contains invalid control characters".to_string());
    }

    let mut result = String::new();
    let mut chunk = String::new();

    for ch in value.chars() {
        if chunk.len() + ch.len_utf8() > 42 {
            if !result.is_empty() {
                result.push(' ');
            }

            result.push_str(&format!(
                "=?UTF-8?B?{}?=",
                STANDARD.encode(chunk.as_bytes())
            ));

            chunk.clear();
        }

        chunk.push(ch);
    }

    if !chunk.is_empty() {
        if !result.is_empty() {
            result.push(' ');
        }

        result.push_str(&format!(
            "=?UTF-8?B?{}?=",
            STANDARD.encode(chunk.as_bytes())
        ));
    }

    HeaderValue::from_str(&result).map_err(|_| "Invalid encoded notification metadata".to_string())
}

#[command]
pub async fn ntfy_publish(app: AppHandle, input: PublishInput) -> Result<(), String> {
    if (input.message.trim().is_empty() && input.attachment.is_none())
        || input.message.len() > 4096
        || input.title.len() > 256
        || !(1..=5).contains(&input.priority)
        || input.tags.len() > 20
        || input.tags.iter().any(|tag| tag.len() > 64)
    {
        return Err(
            "Enter a message up to 4096 bytes, a title up to 256 bytes, and a priority from 1 to 5"
                .to_string(),
        );
    }

    let id = input.topic_id.clone();

    let (topic, server, credentials) = run(app.state::<DbState>(), move |connection| {
        let topic = repository::topic(connection, &id)?;
        let server = repository::server(connection, &topic.server_id)?;
        let credentials = repository::credentials(connection, &topic.server_id)?;

        Ok((topic, server, credentials))
    })
    .await?;

    if !server.enabled {
        return Err("Sign in to this server to publish".to_string());
    }

    let service = app.state::<ServiceState>();
    let client = &service.client;

    let request = if let Some(attachment) = input.attachment {
        if attachment.data.len() > MAX_ATTACHMENT_BYTES.div_ceil(3) * 4 {
            return Err("Attachment exceeds the 15 MB upload limit".to_string());
        }

        let bytes = STANDARD
            .decode(&attachment.data)
            .map_err(|_| "Invalid attachment data".to_string())?;

        if bytes.is_empty() || bytes.len() > MAX_ATTACHMENT_BYTES {
            return Err("Choose an attachment between 1 byte and 15 MB".to_string());
        }

        let filename = sanitize(&attachment.name);

        if filename.is_empty() || filename == "." || filename == ".." || filename.len() > 200 {
            return Err("Invalid attachment file name".to_string());
        }

        let extension = Path::new(&filename)
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        if ![
            "png", "jpg", "jpeg", "gif", "webp", "avif", "bmp", "heic", "heif", "tif", "tiff",
            "mp4", "webm", "mov", "m4v",
        ]
        .contains(&extension.as_str())
        {
            return Err("Only image and video attachments are supported".to_string());
        }

        let title = ntfy_header(&input.title)?;
        let message = ntfy_header(&input.message)?;

        let tags = HeaderValue::from_bytes(input.tags.join(",").as_bytes())
            .map_err(|_| "Tags contain characters invalid for HTTP headers".to_string())?;

        client
            .post(http::endpoint(&server.url, &topic.topic)?)
            .timeout(Duration::from_secs(120))
            .header("X-Filename", ntfy_header(&filename)?)
            .header("X-Title", title)
            .header("X-Message", message)
            .header("X-Priority", input.priority.to_string())
            .header("X-Tags", tags)
            .header("X-Markdown", if input.markdown { "yes" } else { "no" })
            .body(bytes)
    } else {
        client
            .post(http::endpoint(&server.url, "")?)
            .timeout(Duration::from_secs(20))
            .json(&json!({
                "topic": topic.topic,
                "title": input.title,
                "message": input.message,
                "markdown": input.markdown,
                "priority": input.priority,
                "tags": input.tags,
            }))
    };

    http::checked(http::authenticate(request, &credentials)?).await?;

    Ok(())
}

#[command]
pub async fn ntfy_reconnect(app: AppHandle) -> Result<(), String> {
    let state = app.state::<ServiceState>();

    let _gate = state.gate.lock().await;

    service::restart(&app).await
}

#[command]
pub async fn ntfy_preferences(
    app: AppHandle,
    preview: Option<bool>,
    show_tags: Option<bool>,
    scale: Option<u32>,
    colour: Option<String>,
) -> Result<NtfyPreferences, String> {
    if let Some(size) = scale
        && (!(80..=150).contains(&size) || size % 10 != 0)
    {
        return Err("UI scale must be between 80 and 150 in steps of 10".into());
    }

    if let Some(value) = colour.as_deref()
        && !matches!(
            value,
            "default" | "cream" | "coffee" | "mist" | "mauve" | "olive" | "teal" | "cyan"
        )
    {
        return Err("Invalid colour palette".into());
    }

    let settings = run(app.state::<DbState>(), move |connection| {
        if let Some(preview) = preview {
            connection
                .execute(
                    "INSERT INTO app_meta (key, value) VALUES ('notification_preview', ?1)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                    [if preview { "1" } else { "0" }],
                )
                .map_err(|error| error.to_string())?;
        }

        if let Some(show_tags) = show_tags {
            connection
                .execute(
                    "INSERT INTO app_meta (key, value) VALUES ('show_tags', ?1)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                    [if show_tags { "1" } else { "0" }],
                )
                .map_err(|error| error.to_string())?;
        }

        if let Some(size) = scale {
            connection
                .execute(
                    "INSERT INTO app_meta (key, value) VALUES ('scale', ?1)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                    [size.to_string()],
                )
                .map_err(|error| error.to_string())?;
        }

        if let Some(colour) = colour {
            connection
                .execute(
                    "INSERT INTO app_meta (key, value) VALUES ('colour', ?1)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                    [colour],
                )
                .map_err(|error| error.to_string())?;
        }

        let preview = repository::meta(connection, "notification_preview")?.as_deref() == Some("1");

        let show_tags = repository::meta(connection, "show_tags")?.as_deref() != Some("0");

        let scale = repository::meta(connection, "scale")?
            .and_then(|value| value.parse::<u32>().ok())
            .filter(|scale| (80..=150).contains(scale) && scale % 10 == 0)
            .unwrap_or(100);

        let colour = repository::meta(connection, "colour")?
            .filter(|value| {
                matches!(
                    value.as_str(),
                    "default" | "cream" | "coffee" | "mist" | "mauve" | "olive" | "teal" | "cyan"
                )
            })
            .unwrap_or_else(|| "default".to_string());

        Ok(NtfyPreferences {
            colour,
            preview,
            show_tags,
            scale,
        })
    })
    .await?;

    for window in app.webview_windows().values() {
        window
            .set_zoom(f64::from(settings.scale) / 100.0)
            .map_err(|error| error.to_string())?;
    }

    let _ = app.emit("ntfy:colour", &settings.colour);

    Ok(settings)
}

#[command]
pub fn ntfy_open_url(app: AppHandle, url: String) -> Result<(), String> {
    let url = Url::parse(&url).map_err(|_| "Invalid link".to_string())?;

    if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
        return Err("Only HTTPS links without embedded credentials can be opened".to_string());
    }

    app.opener()
        .open_url(url.as_str(), None::<&str>)
        .map_err(|_| "Cannot open this link".to_string())
}

#[command]
pub async fn get_url(app: AppHandle) -> Result<Option<String>, String> {
    run(app.state::<DbState>(), |connection| {
        let servers = repository::servers(connection)?;

        let url = servers
            .into_iter()
            .find(|server| server.enabled)
            .map(|server| server.url);

        Ok(url)
    })
    .await
}

#[command]
pub async fn ntfy_notification_click(
    app: AppHandle,
    row_id: Option<i64>,
) -> Result<Option<String>, String> {
    let target = if let Some(row_id) = row_id {
        run(app.state::<DbState>(), move |connection| {
            repository::notification_target(connection, row_id)
        })
        .await?
    } else {
        None
    };

    if let Some((_, Some(click))) = target.as_ref()
        && let Ok(parsed) = Url::parse(click)
        && parsed.scheme() == "https"
        && parsed.username().is_empty()
        && parsed.password().is_none()
    {
        ntfy_open_url(app, click.clone())?;

        return Ok(None);
    }

    show_main_window(&app);

    Ok(target.map(|(topic_id, _)| topic_id))
}
