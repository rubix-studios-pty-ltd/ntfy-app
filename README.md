# Ntfy App

A cross-platform desktop client for [ntfy.sh](https://ntfy.sh) and self-hosted ntfy instances. Built with [Rust](https://www.rust-lang.org/), [Tauri](https://tauri.app/), and [Next.js](https://nextjs.org/).

Automatic updates are disabled by default to reduce background activity, external requests to GitHub, and unnecessary resource usage. Update checking and installation are user controlled through the system tray.

[![GitHub License](https://img.shields.io/github/license/rubix-studios-pty-ltd/ntfy-app)](LICENSE)
[![GitHub Release](https://img.shields.io/github/v/release/rubix-studios-pty-ltd/ntfy-app)](https://github.com/rubix-studios-pty-ltd/ntfy-app/releases)
[![GitHub Repo Size](https://img.shields.io/github/repo-size/rubix-studios-pty-ltd/ntfy-app)](https://github.com/rubix-studios-pty-ltd/ntfy-app)
[![GitHub Last Commit](https://img.shields.io/github/last-commit/rubix-studios-pty-ltd/ntfy-app)](https://github.com/rubix-studios-pty-ltd/ntfy-app/commits/main)

![Main Dashboard](docs/screenshot/main.png)
![Automation](docs/screenshot/automation.png)
![Logs](docs/screenshot/logs.png)
![Schedule](docs/screenshot/schedule.png)
![Light Theme](docs/screenshot/light.png)

## Features

- **Notifications**: Receive native desktop notifications from any ntfy topic
- **Webhook Builder**: Generate authenticated webhook URLs for your topics
- **Schedules**: Schedule working hours for notification alerts and suppression
- **Self-hosted**: Connect to your own ntfy instance or use ntfy.sh
- **Cross-platform**: Windows, Linux, and macOS (Intel & Apple Silicon)
- **Hotkeys**: Hotkey navigation and topic controls
- **System Tray**: Runs quietly in the background with tray controls
- **Lightweight**: Built with Rust and Tauri for minimal resource usage
- **Modern UI**: Next.js, React, and Tailwind CSS
- **Automations**: Trigger local programs, scripts, URLs, and system actions
  based on incoming ntfy messages
- **Themes**: Light, dark, and system appearance modes with eight colour palettes

> **Note:** Automation topics should be reserved and access-controlled.
> For self-hosted instances, use ntfy ACL to restrict publish access
> to trusted users only.

## macOS

macOS may block unsigned applications on first launch. Open Terminal and run the following command once before opening the app:

```bash
xattr -cr "/Applications/Ntfy App.app"
```

## Security

Please refer to [SECURITY.md](SECURITY.md) for security vulnerability reporting guidelines.

## Changelog

See [CHANGELOG.md](CHANGELOG.md) for release notes and version history.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Support

For support or inquiries:

- LinkedIn: [rubixvi](https://www.linkedin.com/in/rubixvi/)
- Website: [Rubix Studios](https://rubixstudios.com.au)

## Author

Rubix Studios  
[https://rubixstudios.com.au](https://rubixstudios.com.au)
