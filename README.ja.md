<p align="center">
  <img src="extra/logo/nebula.png" alt="Pebrel アイコン" width="128" height="128" />
</p>

<h1 align="center">Pebrel</h1>

<p align="center">
  <strong>高速で GPU アクセラレーションに対応した、クロスプラットフォームのターミナル・SSH ワークスペース・ネイティブ AI CLI ハブ。</strong>
</p>

<p align="center">
  Rust と GPUI で構築され、Windows、macOS、Linux、Android で動作します。
</p>

<p align="center">
  <a href="https://github.com/RohnTimeMagic/pebrel/releases/latest"><img src="https://img.shields.io/github/v/release/RohnTimeMagic/pebrel?style=flat-square&color=2f81f7&logo=github" alt="最新リリース" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/RohnTimeMagic/pebrel?style=flat-square&color=3fb950" alt="ライセンス" /></a>
  <a href="https://github.com/RohnTimeMagic/pebrel/stargazers"><img src="https://img.shields.io/github/stars/RohnTimeMagic/pebrel?style=flat-square&color=ffd33d&logo=github" alt="Stars" /></a>
</p>

<p align="center">
  <a href="#ダウンロード"><strong>ダウンロード</strong></a> ·
  <a href="#ドキュメント"><strong>ドキュメント</strong></a> ·
  <a href="CHANGELOG.md"><strong>変更履歴</strong></a> ·
  <a href="CONTRIBUTING.md"><strong>コントリビュート</strong></a>
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <strong>日本語</strong>
</p>

> **フォークについて：** このリポジトリは
> [RohnTimeMagic/pebrel](https://github.com/RohnTimeMagic/pebrel) として独立に
> メンテナンスされている、上流 [Kuddev/pebrel](https://github.com/Kuddev/pebrel)
> プロジェクトのフォークです。機能やリリースのペースは上流と異なる場合があります。
> 問題はこのリポジトリへ報告してください。

<p align="center">
  <img src="docs/screenshots/nebula-top-tabs.png" alt="Pebrel のターミナルタブ" width="1040" />
</p>

## 主な特徴

Pebrel（旧称 Nebula）は、ローカルのシェル、リモートの SSH/SFTP ホスト、プロジェクトファイル、AI コマンドラインツールを、デスクトップと Android にまたがる GPU アクセラレーション対応のネイティブワークスペースに統合します。

- **ネイティブ GPU ワークスペース** — Rust と GPUI による描画、上部タブと折りたたみ可能なセッションマネージャーの左レール、ドラッグ可能な分割ペイン、レイアウト保存、フロスト／半透明テーマ、Windows でのバックグラウンド常駐、11 の UI 言語に対応。
- **ファーストクラスの AI CLI ハブ** — 専用アイコンとアクティビティ表示、フック連携による進捗・注意シグナル、発生元ペインに紐付いた通知、クリップボード画像の貼り付け、WebView を使わないネイティブの Markdown／LaTeX 回答リーダー。
- **プラグイン不要のインテリジェント補完** — シェルプラグインや AI リクエストなしで、Git ブランチ、プロジェクトスクリプト、SSH エイリアス、WSL ディストリビューション、カレントディレクトリのファイルを自動検出。Inline・List・Hybrid モードを選択可能。
- **組み込みの SSH・SFTP・バージョン管理** — 複数項目での SSH ホスト検索、SSH config エイリアス、踏み台・プロキシ、SFTP 閲覧・転送、ローカルファイルツリー、統合 Git/SVN 操作。
- **デスクトップ + Android コンパニオン** — OpenSSH/SFTP、tmux、セルフホストリレー経由の QR ペアリングを備えたネイティブ Android プレビューアプリ。
- **Lua 設定と自動化対応** — 検証とライブリロードを備えた Lua 設定（既存の TOML 設定も互換維持）と、自動化向けの CLI ランタイム制御。

## ダウンロード

**[最新のリリース](https://github.com/RohnTimeMagic/pebrel/releases/latest)** からお使いの環境に合ったパッケージを選んでください。

| プラットフォーム | アーキテクチャ | パッケージ | チャネル |
| --- | --- | --- | --- |
| Windows 10 1809+ / 11 | `x64`, `ARM64` | インストーラー（`-setup.exe`）、ポータブル版 `.zip` | Stable |
| macOS 14+ *（CI は macOS 15 で検証）* | Apple Silicon (`arm64`), Intel (`x64`) | `.dmg` | Preview |
| Linux（`glibc 2.35+`） | `x64` | `.AppImage`, `.deb`, ポータブル版 `.tar.gz` | Preview |
| Android | ユニバーサル（`arm64-v8a`, `x86_64`） | `.apk` | Preview |
| セルフホストリレー | Linux（`x86_64`, `aarch64`） | `Pebrel-v<version>-relay-manual.tar.gz` | Preview |

- **Windows**：`-setup.exe` を実行するか、`.zip` を展開して同梱ディレクトリごと保持したまま `pebrel.exe` を起動してください。
- **macOS**：`.dmg` を開いて Pebrel を「アプリケーション」にドラッグしてください。アドホック署名のプレビュー版では初回起動時に **システム設定 → プライバシーとセキュリティ** で **このまま開く** が必要な場合があります。
- **Linux**：`.deb` をインストールするか、`.AppImage` に実行権限を付与、または `.tar.gz` を展開してください。
- **Android とリレー**：スマートフォンに `.apk` をインストールします。セルフホストリレー経由でデスクトップとペアリングするには、モバイルアプリ側で SSH ホストを設定してリレーをインストールした後、デスクトップの **Settings → Phone connection → Relay** で同じホストを選んでペアリング QR コードをスキャンしてください。詳しくは [オフラインリレー導入手順](mobile/relay-native/INSTALL.md) をご覧ください。

詳細なシステム要件、ネイティブトレイ／ショートカット連携、旧 Nebula からのアップグレード手順は [INSTALL.md](INSTALL.md) を参照してください。

## 機能ハイライト

### AI CLI ワークフローと分割ペイン

Claude Code、Codex、OpenCode、ローカルシェルを並べて同時に操作できます。ペインごとの作業ディレクトリ、フックによるアクティビティ表示、ペイン連動通知、オプションのセッション復元、ローカル／WSL／SSH へのクリップボード PNG 画像貼り付けに対応しています。

<p align="center">
  <img src="docs/screenshots/split-ai-workflows.png" alt="分割ペインで動作する OpenCode、Claude Code、Codex" width="1040" />
</p>

### プラグイン不要のインテリジェント補完

Git リポジトリ、npm／プロジェクトスクリプト、SSH 設定、WSL ディストリビューション、カレントディレクトリから候補をリアルタイムに提示します。初回入力から機能し、シェル補完プラグインや AI 呼び出しは不要です。設定で **Inline**、**List**、**Hybrid** から選べます。

<p align="center">
  <img src="docs/screenshots/intelligent-completion.gif" alt="Pebrel での Git、npm、SSH、WSL、cat の初回使用時の補完" width="960" />
</p>

<details>
<summary>履歴補完との違い</summary>

履歴補完はすでに実行したコマンドを呼び出します（例：`echo dep` → `echo deployment finished`）。上のインテリジェント補完は過去の履歴に頼らず、現在の環境から直接候補を発見します。

<p align="center">
  <img src="docs/screenshots/history-completion.gif" alt="履歴補完で以前に実行したコマンドを呼び出している様子" width="960" />
</p>

</details>

### ネイティブ SSH・SFTP とドキュメント組版

保存済みホスト、SSH config エイリアス、踏み台、プロキシ、秘密鍵／対話認証、ホスト鍵検証をネイティブに備えています。リモート SFTP の閲覧・転送に加え、WebView を使わないネイティブの Markdown／数式組版やライト・ダーク・半透明テーマを切り替えられます。

<p align="center">
  <img src="docs/screenshots/ssh.gif" alt="ネイティブの SSH セッション" width="1040" />
</p>

<p align="center">
  <img src="docs/screenshots/native-math-rendering.png" alt="WebView を使わないネイティブの Markdown と数式レンダリング" width="1040" />
</p>

<p align="center">
  <img src="docs/screenshots/themes.png" alt="Pebrel のアプリケーションテーマ" width="1040" />
</p>

## 設定とビルド

### Lua による設定

```sh
pebrel config init --language en-US
pebrel config check
```

Lua 設定は `require 'pebrel'` と `pebrel.config_builder()` を使用し、ライブリロードとエラー時の前回有効設定への自動フォールバックを備えています。既存の TOML 設定も引き続きサポートされます。詳しくは [docs/lua-configuration.md](docs/lua-configuration.md) をご覧ください。

### ソースからのビルド

固定された Rust ツールチェーンと各プラットフォームの依存関係を導入した状態で（[INSTALL.md](INSTALL.md) を参照）実行します：

```sh
cargo build --release --locked -p pebrel --bin pebrel --features gpui-shell
```

`gpui-shell` が既定の製品インターフェースです。旧レンダラーは明示的な `legacy-shell` フィーチャーを指定した場合のみビルドされます。

## ドキュメント

ドキュメントはこのリポジトリに含まれています：

| トピック | ガイド |
| --- | --- |
| はじめに | [インストール](INSTALL.md) · [変更履歴](CHANGELOG.md) |
| 設定と自動化 | [Lua 設定](docs/lua-configuration.md) · [Runtime 制御 API](docs/runtime-control-api.md) · [Runtime API Schema](docs/runtime-api-v1.schema.json) |
| リモートとモバイル | [オフラインリレー導入手順](mobile/relay-native/INSTALL.md) · [Runtime Skill](docs/skills/pebrel-runtime/SKILL.md) |
| 開発・設計 | [アーキテクチャ](docs/architecture.md) · [国際化](docs/internationalization.md) · [エンジニアリング契約](docs/project-constraints.md) · [エンジニアリング根拠](docs/engineering-evidence.md) |

## リンク

<p>
  <a href="https://github.com/RohnTimeMagic/pebrel/issues"><img src="https://img.shields.io/badge/GitHub-Issues-24292f?style=for-the-badge&logo=github&logoColor=white" alt="GitHub Issues" /></a>
  <a href="https://github.com/RohnTimeMagic/pebrel/releases"><img src="https://img.shields.io/badge/GitHub-Releases-2f81f7?style=for-the-badge&logo=github&logoColor=white" alt="GitHub Releases" /></a>
</p>

## コントリビュートとセキュリティ

- Pull Request を歓迎します。提出前に [CONTRIBUTING.md](CONTRIBUTING.md) と [docs/architecture.md](docs/architecture.md) をお読みください。
- 脆弱性の非公開報告については [SECURITY.md](SECURITY.md) を参照してください。

## 謝辞

Pebrel はオープンソースのターミナル、UI、フォントコンポーネントの上に構築されています。出所、著作権、ライセンスの表示は [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES) と [licenses/](licenses/) に保存されています。

このリポジトリは上流 [Kuddev/pebrel](https://github.com/Kuddev/pebrel) プロジェクトのフォークであり、上流の著作権およびライセンス表示を保持しています。

## ライセンス

Pebrel は **[GNU General Public License v3.0](LICENSE)**（`GPL-3.0-or-later`）の下で公開されています。
