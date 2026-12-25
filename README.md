<p align="center">
  <img src="extra/logo/nebula.png" alt="Pebrel icon" width="128" height="128" />
</p>

<h1 align="center">Pebrel</h1>

<p align="center">
  <strong>A fast, GPU-accelerated cross-platform terminal, SSH workspace, and native home for AI CLI workflows.</strong>
</p>

<p align="center">
  Built with Rust and GPUI for Windows, macOS, Linux, and Android.
</p>

<p align="center">
  <a href="https://github.com/RohnTimeMagic/pebrel/releases/latest"><img src="https://img.shields.io/github/v/release/RohnTimeMagic/pebrel?style=flat-square&color=2f81f7&logo=github" alt="Latest Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/RohnTimeMagic/pebrel?style=flat-square&color=3fb950" alt="License" /></a>
  <a href="https://github.com/RohnTimeMagic/pebrel/stargazers"><img src="https://img.shields.io/github/stars/RohnTimeMagic/pebrel?style=flat-square&color=ffd33d&logo=github" alt="Stars" /></a>
</p>

<p align="center">
  <a href="#download"><strong>Download</strong></a> ·
  <a href="#documentation"><strong>Documentation</strong></a> ·
  <a href="CHANGELOG.md"><strong>Changelog</strong></a> ·
  <a href="CONTRIBUTING.md"><strong>Contributing</strong></a>
</p>

<p align="center">
  <strong>English</strong> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a>
</p>

> **Fork notice:** This repository is maintained independently at
> [RohnTimeMagic/pebrel](https://github.com/RohnTimeMagic/pebrel), based on the
> upstream [Kuddev/pebrel](https://github.com/Kuddev/pebrel) project. Features and
> release cadence may differ from upstream. Please report issues against this
> repository.

<p align="center">
  <img src="docs/screenshots/nebula-top-tabs.png" alt="Terminal tabs in Pebrel" width="1040" />
</p>

## Highlights

Pebrel (formerly Nebula) unifies local shells, remote SSH/SFTP hosts, project files, and AI coding CLIs in a native GPU-accelerated workspace across desktop and Android.

- **Native GPU Workspace** — Rust & GPUI interface with top tabs, a collapsible session manager rail, draggable split panes, saved layouts, frosted/translucent themes, Windows background residency, and 11 UI languages.
- **First-Class AI CLI Hub** — Dedicated icons, activity states, hook-driven progress/attention signals, pane-scoped notifications, clipboard image pasting, and a native Markdown/LaTeX answer reader with no WebView.
- **Zero-Plugin Intelligent Completion** — Built-in engine that discovers Git branches, project scripts, SSH aliases, WSL distributions, and current-directory files with Inline, List, and Hybrid modes.
- **Built-in SSH, SFTP & Version Control** — Multi-field SSH host search, SSH config aliases, jump hosts & proxies, SFTP browsing/transfers, local file tree, and integrated Git/SVN workflows.
- **Desktop + Android Companion** — Native Android preview app with OpenSSH/SFTP, tmux support, and QR pairing over a self-hosted relay.
- **Scriptable & Automation-Ready** — Validated live-reloading Lua configuration (with TOML compatibility) and CLI runtime controls.

## Download

Download the matching package from the **[latest release](https://github.com/RohnTimeMagic/pebrel/releases/latest)**.

| Platform | Architecture | Packages | Channel |
| --- | --- | --- | --- |
| Windows 10 1809+ / 11 | `x64`, `ARM64` | Installer (`-setup.exe`), portable `.zip` | Stable |
| macOS 14+ *(CI verified on macOS 15)* | Apple Silicon (`arm64`), Intel (`x64`) | `.dmg` | Preview |
| Linux (`glibc 2.35+`) | `x64` | `.AppImage`, `.deb`, portable `.tar.gz` | Preview |
| Android | Universal (`arm64-v8a`, `x86_64`) | `.apk` | Preview |
| Self-hosted Relay | Linux (`x86_64`, `aarch64`) | `Pebrel-v<version>-relay-manual.tar.gz` | Preview |

- **Windows**: Run `-setup.exe`, or extract the `.zip` and launch `pebrel.exe` while keeping the bundled directories together.
- **macOS**: Open the `.dmg` and drag Pebrel into Applications. Ad-hoc-signed preview builds may require **Open Anyway** in **System Settings → Privacy & Security** on first launch.
- **Linux**: Install the `.deb`, make the `.AppImage` executable, or extract the `.tar.gz`.
- **Android & Relay**: Install the `.apk` on your phone. To pair desktop sessions through a self-hosted relay, configure an SSH host in the mobile app, install the relay, then select the host under desktop **Settings → Phone connection → Relay** to scan the pairing QR code. See [Offline Relay Installation](mobile/relay-native/INSTALL.md).

See [INSTALL.md](INSTALL.md) for full platform requirements, native tray/shortcut setup, and upgrading from Nebula.

## Feature Tour

### AI CLI Workflows & Split Panes

Run Claude Code, Codex, OpenCode, and local shells side by side with per-pane working directories, hook-backed activity indicators, pane-linked notifications, optional session restoration, and clipboard PNG image pasting across local, WSL, and SSH sessions.

<p align="center">
  <img src="docs/screenshots/split-ai-workflows.png" alt="OpenCode, Claude Code, and Codex running in split panes" width="1040" />
</p>

### Zero-Plugin Intelligent Completion

Get live candidates from your Git repository, npm/project scripts, SSH config, WSL distributions, and current directory—even on first use, without a shell plugin or AI call. Choose **Inline**, **List**, or **Hybrid** completion in Settings.

<p align="center">
  <img src="docs/screenshots/intelligent-completion.gif" alt="First-use completion for Git, npm, SSH, WSL, and cat in Pebrel" width="960" />
</p>

<details>
<summary>How history completion differs</summary>

History completion recalls commands you have already executed (`echo dep` → `echo deployment finished`), while intelligent completion above discovers candidates directly from your environment.

<p align="center">
  <img src="docs/screenshots/history-completion.gif" alt="Recalling a previously executed command with history completion" width="960" />
</p>

</details>

### Native SSH, SFTP & Document Rendering

Connect with saved hosts, SSH config aliases, jump hosts, proxies, key/interactive authentication, and host-key verification. Browse remote SFTP directories, open captured AI answers or Markdown files with native mathematical typesetting, and switch between light, dark, and translucent themes.

<p align="center">
  <img src="docs/screenshots/ssh.gif" alt="Native SSH session in Pebrel" width="1040" />
</p>

<p align="center">
  <img src="docs/screenshots/native-math-rendering.png" alt="Native Markdown and formula rendering without a WebView" width="1040" />
</p>

<p align="center">
  <img src="docs/screenshots/themes.png" alt="Application themes in Pebrel" width="1040" />
</p>

## Configuration & Building

### Configure with Lua

```sh
pebrel config init --language en-US
pebrel config check
```

Lua configuration uses `require 'pebrel'` and `pebrel.config_builder()` with live reload and automatic fallback to the last valid config. Existing TOML configurations remain supported. See [docs/lua-configuration.md](docs/lua-configuration.md).

### Build from Source

With the pinned Rust toolchain and platform dependencies installed (see [INSTALL.md](INSTALL.md)):

```sh
cargo build --release --locked -p pebrel --bin pebrel --features gpui-shell
```

`gpui-shell` is the default product interface; the legacy renderer is only compiled behind the explicit `legacy-shell` feature.

## Documentation

Documentation lives in this repository:

| Topic | Guide |
| --- | --- |
| Getting Started | [Installation](INSTALL.md) · [Changelog](CHANGELOG.md) |
| Configuration & Automation | [Lua Configuration](docs/lua-configuration.md) · [Runtime Control API](docs/runtime-control-api.md) · [Runtime API Schema](docs/runtime-api-v1.schema.json) |
| Remote & Mobile | [Offline Relay Installation](mobile/relay-native/INSTALL.md) · [Runtime Skill](docs/skills/pebrel-runtime/SKILL.md) |
| Engineering | [Architecture](docs/architecture.md) · [Internationalization](docs/internationalization.md) · [Engineering Contracts](docs/project-constraints.md) · [Engineering Evidence](docs/engineering-evidence.md) |

## Links

<p>
  <a href="https://github.com/RohnTimeMagic/pebrel/issues"><img src="https://img.shields.io/badge/GitHub-Issues-24292f?style=for-the-badge&logo=github&logoColor=white" alt="GitHub Issues" /></a>
  <a href="https://github.com/RohnTimeMagic/pebrel/releases"><img src="https://img.shields.io/badge/GitHub-Releases-2f81f7?style=for-the-badge&logo=github&logoColor=white" alt="GitHub Releases" /></a>
</p>

## Contributing & Security

- Contributions are welcome—please read [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/architecture.md](docs/architecture.md) before opening a pull request.
- To report a vulnerability privately, see [SECURITY.md](SECURITY.md).

## Acknowledgements

Pebrel builds on open-source terminal, UI, and font components. Provenance, copyright, and license notices are preserved in [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES) and [licenses/](licenses/).

This repository is a fork of the upstream [Kuddev/pebrel](https://github.com/Kuddev/pebrel) project; upstream copyright and license notices are preserved.

## License

Pebrel is licensed under the **[GNU General Public License v3.0](LICENSE)** (`GPL-3.0-or-later`).
