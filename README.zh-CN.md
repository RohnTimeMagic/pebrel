<p align="center">
  <img src="extra/logo/nebula.png" alt="Pebrel 图标" width="128" height="128" />
</p>

<h1 align="center">Pebrel</h1>

<p align="center">
  <strong>快速、GPU 加速的跨平台终端、SSH 工作区与原生 AI CLI 会话空间。</strong>
</p>

<p align="center">
  基于 Rust 与 GPUI 构建，覆盖 Windows、macOS、Linux 与 Android。
</p>

<p align="center">
  <a href="https://github.com/RohnTimeMagic/pebrel/releases/latest"><img src="https://img.shields.io/github/v/release/RohnTimeMagic/pebrel?style=flat-square&color=2f81f7&logo=github" alt="最新版本" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/RohnTimeMagic/pebrel?style=flat-square&color=3fb950" alt="许可协议" /></a>
  <a href="https://github.com/RohnTimeMagic/pebrel/stargazers"><img src="https://img.shields.io/github/stars/RohnTimeMagic/pebrel?style=flat-square&color=ffd33d&logo=github" alt="Stars" /></a>
</p>

<p align="center">
  <a href="#下载"><strong>立即下载</strong></a> ·
  <a href="#文档索引"><strong>使用文档</strong></a> ·
  <a href="CHANGELOG.md"><strong>更新日志</strong></a> ·
  <a href="CONTRIBUTING.md"><strong>参与贡献</strong></a>
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>简体中文</strong> · <a href="README.ja.md">日本語</a>
</p>

> **Fork 说明：** 本仓库由
> [RohnTimeMagic/pebrel](https://github.com/RohnTimeMagic/pebrel) 独立维护，基于上游
> [Kuddev/pebrel](https://github.com/Kuddev/pebrel) 项目。功能与发布节奏可能与上游不同。
> 请将问题反馈到本仓库。

<p align="center">
  <img src="docs/screenshots/nebula-top-tabs.png" alt="Pebrel 终端标签" width="1040" />
</p>

## 核心特性

Pebrel（原名 Nebula）将本地 Shell、远程 SSH/SFTP 主机、项目文件与 AI 命令行工具整合进同一个 GPU 加速的原生工作区，覆盖桌面端与 Android。

- **原生 GPU 工作区** — 基于 Rust 与 GPUI 渲染，采用顶部标签与可折叠的会话管理器左轨，支持拖拽分屏、布局持久化、雾面/透明主题、Windows 后台驻留与 11 种界面语言。
- **原生 AI CLI 中心** — 专属图标与运行态、基于 Hook 的进度与待处理提醒、窗格级通知跳转、剪贴板图片粘贴，以及不依赖 WebView 的原生 Markdown/LaTeX 回答阅读器。
- **零插件智能补齐** — 内置补齐引擎，无需 Shell 插件或 AI 请求即可发现 Git 分支、项目脚本、SSH 别名、WSL 发行版与当前目录文件，支持行内、列表与混合模式。
- **内置 SSH、SFTP 与版本控制** — 多字段主机检索、SSH 配置别名、跳板机与代理、SFTP 浏览与传输、本地文件树及集成 Git/SVN 操作。
- **桌面端 + Android 伴侣端** — 原生 Android 预览版应用，支持 OpenSSH/SFTP、tmux 与基于自建中转的扫码配对。
- **Lua 配置与自动化控制** — 支持校验与热重载的 Lua 配置（兼容既有 TOML 配置）及命令行 Runtime 控制能力。

## 下载

前往 **[GitHub Releases 最新发布](https://github.com/RohnTimeMagic/pebrel/releases/latest)** 下载对应平台安装包。

| 平台 | 架构 | 安装包 | 渠道 |
| --- | --- | --- | --- |
| Windows 10 1809+ / 11 | `x64`、`ARM64` | 安装器（`-setup.exe`）、便携版 `.zip` | Stable |
| macOS 14+ *（CI 实测于 macOS 15）* | Apple Silicon (`arm64`)、Intel (`x64`) | `.dmg` | Preview |
| Linux（`glibc 2.35+`） | `x64` | `.AppImage`、`.deb`、便携版 `.tar.gz` | Preview |
| Android | 通用版（`arm64-v8a`、`x86_64`） | `.apk` | Preview |
| 自建中转套件 | Linux（`x86_64`、`aarch64`） | `Pebrel-v<版本>-relay-manual.tar.gz` | Preview |

- **Windows**：运行 `-setup.exe` 安装，或解压 `.zip` 后直接启动 `pebrel.exe`（保留随包目录结构）。
- **macOS**：打开 `.dmg` 并将 Pebrel 拖入“应用程序”。临时签名的预览版首次启动可能需要在 **系统设置 → 隐私与安全性** 中点击 **仍要打开**。
- **Linux**：安装 `.deb`，为 `.AppImage` 赋予执行权限，或解压 `.tar.gz` 运行。
- **Android 与自建中转**：在手机安装 `.apk`。如需通过自建中转配对桌面会话，请先在手机端添加 SSH 主机并完成中转安装，随后在桌面端 **设置 → 手机连接 → 中转服务器** 选择同一主机生成二维码扫码配对。详见 [离线中转安装说明](mobile/relay-native/INSTALL.md)。

完整平台要求、系统托盘/快捷终端集成与旧版 Nebula 升级步骤，请参阅 [INSTALL.md](INSTALL.md)。

## 功能一览

### AI CLI 工作流与分屏

在同一个窗口内并行运行 Claude Code、Codex、OpenCode 与本地 Shell，支持窗格独立工作目录、Hook 驱动的活动状态、定位到来源窗格的通知、可选会话恢复，以及在本地、WSL 与 SSH 中直接粘贴剪贴板图片。

<p align="center">
  <img src="docs/screenshots/split-ai-workflows.png" alt="OpenCode、Claude Code 与 Codex 分屏工作流" width="1040" />
</p>

### 零插件智能补齐

直接从当前 Git 仓库、npm/项目脚本、SSH 配置、WSL 发行版与当前目录发现候选，首次输入即可补齐，无需额外 Shell 插件或 AI 请求。设置中可自由切换**行内**、**列表**或**混合**模式。

<p align="center">
  <img src="docs/screenshots/intelligent-completion.gif" alt="Pebrel 首次输入 Git、npm、SSH、WSL 和 cat 时的智能补齐" width="960" />
</p>

<details>
<summary>历史补齐与智能补齐的区别</summary>

历史补齐用于回填曾经执行过的命令（例如 `echo dep` → `echo deployment finished`）；而上方演示的智能补齐直接从当前环境实时发现候选。

<p align="center">
  <img src="docs/screenshots/history-completion.gif" alt="从历史记录补齐已执行过的命令" width="960" />
</p>

</details>

### 原生 SSH、SFTP 与文档排版

内置主机管理、SSH 配置别名、跳板与代理、密钥/交互认证与主机密钥校验；支持 SFTP 文件传输、无 WebView 的原生 Markdown 与数学公式排版，以及丰富的浅色、深色与毛玻璃主题。

<p align="center">
  <img src="docs/screenshots/ssh.gif" alt="原生 SSH 会话" width="1040" />
</p>

<p align="center">
  <img src="docs/screenshots/native-math-rendering.png" alt="无 WebView 的原生公式排版" width="1040" />
</p>

<p align="center">
  <img src="docs/screenshots/themes.png" alt="Pebrel 应用主题" width="1040" />
</p>

## 配置与构建

### Lua 配置

```sh
pebrel config init --language zh-CN
pebrel config check
```

Lua 配置通过 `require 'pebrel'` 与 `pebrel.config_builder()` 编写，支持实时热重载，校验失败时自动回退至上一份有效配置，同时兼容既有 TOML 配置。详见 [docs/lua-configuration.md](docs/lua-configuration.md)。

### 从源码构建

安装项目固定的 Rust 工具链及平台依赖（见 [INSTALL.md](INSTALL.md)）后运行：

```sh
cargo build --release --locked -p pebrel --bin pebrel --features gpui-shell
```

`gpui-shell` 为默认产品界面；旧渲染器仅在显式启用 `legacy-shell` 特性时编译。

## 文档索引

完整文档位于本仓库：

| 主题 | 文档入口 |
| --- | --- |
| 快速上手 | [安装说明](INSTALL.md) · [更新日志](CHANGELOG.md) |
| 配置与自动化 | [Lua 配置指南](docs/lua-configuration.md) · [Runtime 控制 API](docs/runtime-control-api.md) · [Runtime API Schema](docs/runtime-api-v1.schema.json) |
| 远程与移动端 | [离线中转安装说明](mobile/relay-native/INSTALL.md) · [Runtime Skill](docs/skills/pebrel-runtime/SKILL.md) |
| 工程与架构 | [架构设计](docs/architecture.md) · [多语言规范](docs/internationalization.md) · [工程约束](docs/project-constraints.md) · [工程依据](docs/engineering-evidence.md) |

## 链接

<p>
  <a href="https://github.com/RohnTimeMagic/pebrel/issues"><img src="https://img.shields.io/badge/GitHub-Issues-24292f?style=for-the-badge&logo=github&logoColor=white" alt="GitHub Issues" /></a>
  <a href="https://github.com/RohnTimeMagic/pebrel/releases"><img src="https://img.shields.io/badge/GitHub-Releases-2f81f7?style=for-the-badge&logo=github&logoColor=white" alt="GitHub Releases" /></a>
</p>

## 参与贡献与安全

- 欢迎提交 Issue 与 Pull Request，提交前请先阅读 [CONTRIBUTING.md](CONTRIBUTING.md) 与 [docs/architecture.md](docs/architecture.md)。
- 如需私密报告安全漏洞，请参阅 [SECURITY.md](SECURITY.md)。

## 致谢

Pebrel 使用了第三方终端、界面和字体组件，组件来源、版权与许可证声明统一保留在 [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES) 和 [licenses/](licenses/) 中。

本仓库基于上游 [Kuddev/pebrel](https://github.com/Kuddev/pebrel) 项目 fork，并保留上游版权与许可证声明。

## 开源许可

本项目采用 **[GNU General Public License v3.0](LICENSE)**（`GPL-3.0-or-later`）开源许可协议。
