<h1 align="center">
  <img
    src="assets/brand/quotametro-mark-teal-compact.svg"
    alt="Quotametro logo"
    width="48"
    align="absmiddle"
  >
  &nbsp;Quotametro
</h1>

<p align="center">
  <strong>Track usage and limits across your AI coding tools.</strong><br>
</p>

<p align="center">
  <a href="https://github.com/starise/Quotametro/actions/workflows/ci.yml"
    ><img
      src="https://github.com/starise/Quotametro/actions/workflows/ci.yml/badge.svg"
      alt="CI status"
    ></a
  >
  <a href="https://github.com/starise/Quotametro/releases/latest"
    ><img src="https://img.shields.io/github/v/release/starise/Quotametro" alt="Latest release"></a
  >
  <a href="https://github.com/starise/Quotametro/releases"
    ><img
      src="https://img.shields.io/github/downloads/starise/Quotametro/total"
      alt="Total downloads"
    ></a
  >
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license"></a>
</p>

<p align="center">
  Windows &middot; macOS &middot; Linux
</p>

<p align="center">
  <a href="https://github.com/starise/Quotametro/releases"><strong>Download</strong></a> &middot;
  <a href="#supported-providers">Supported providers</a> &middot;
  <a href="#features">Features</a> &middot;
  <a href="https://github.com/starise/Quotametro/issues">Report an issue</a>
</p>

---

Quotametro brings usage data from Claude Code, Codex, Cursor, Copilot, and other AI coding providers into one compact desktop dashboard. Monitor session and weekly limits, reset times, token usage, and estimated spend without switching between tools.

<p align="center">
  <img
    src="assets/quotametro-demo.gif"
    alt="Quotametro dashboard showing AI usage in light and dark themes"
    width="840"
  >
</p>

## Download

| Platform    | Architecture          | Package                            |
| :---------- | :-------------------- | :--------------------------------- |
| **Windows** | x64 / ARM64           | NSIS installer (`.exe`)            |
| **macOS**   | Apple Silicon / Intel | Universal DMG (`.dmg`)             |
| **Linux**   | x64 / ARM64           | AppImage / Debian package (`.deb`) |

Get them from the [releases page](https://github.com/starise/Quotametro/releases). Windows installers end in `_x64-setup.exe` or `_arm64-setup.exe`. The macOS DMG requires macOS 11 or later.

### Updates and signing

Quotametro verifies the signature of every update before installing it. Native Windows and macOS code signing is enabled per release; the release notes say whether the installers are signed.

> [!IMPORTANT]
> Installers without native signing may trigger Windows SmartScreen or macOS Gatekeeper warnings. On macOS, approve the app in Privacy & Security. Download Quotametro only from the [releases page](https://github.com/starise/Quotametro/releases).

## Supported providers

| Provider                                         | Available metrics                                                                                                                 |
| :----------------------------------------------- | :-------------------------------------------------------------------------------------------------------------------------------- |
| [**Claude Code**](docs/providers/claude.md)      | Multiple accounts, session and weekly limits, model-specific limits, rate limit resets, token history, estimated spend            |
| [**Codex**](docs/providers/codex.md)             | Session, weekly and monthly limits, Spark limits, extra usage, rate limit resets, token history, model breakdown, estimated spend |
| [**Cursor**](docs/providers/cursor.md)           | Total, Auto and API usage, credits, token history, estimated spend                                                                |
| [**Antigravity**](docs/providers/antigravity.md) | Shared Gemini and Claude quota pools, token history, estimated spend                                                              |
| [**Copilot**](docs/providers/copilot.md)         | Credits, extra usage, chat and completion quotas, organization billing                                                            |
| [**Devin**](docs/providers/devin.md)             | Daily and weekly limits, reset times, extra usage balance                                                                         |
| [**Grok**](docs/providers/grok.md)               | Weekly allowance, extra usage status, token history, estimated spend                                                              |
| [**OpenCode**](docs/providers/opencode.md)       | OpenCode Go session, weekly and monthly spend caps, local hosted usage history                                                    |
| [**OpenRouter**](docs/providers/openrouter.md)   | Credits, balance, key limit, daily, weekly and monthly spend per key                                                              |
| [**Z.ai**](docs/providers/zai.md)                | GLM Coding Plan session, weekly and MCP quotas                                                                                    |
| [**Kimi**](docs/providers/kimi.md)               | Kimi Code session and monthly quotas                                                                                              |
| [**MiniMax**](docs/providers/minimax.md)         | Token Plan session and weekly quotas                                                                                              |

Most providers reuse the sign-in of their own app or CLI. OpenRouter, Z.ai, Kimi, and MiniMax need an API key, which you add in Customize.

## Features

- **Tray or floating dashboard** — View quotas in a compact popup or keep the panel open anywhere on your desktop.
- **Pinned metrics** — Keep important values visible in the system tray or macOS menu bar.
- **Used or remaining quota** — Choose how usage is displayed.
- **Usage history** — Review today, yesterday, and the last 30 days of token usage and estimated spend.
- **Pacing alerts** — See whether your current usage is likely to last until the next reset.
- **Custom layouts** — Reorder providers and metrics, hide rows, and choose what stays visible.
- **Desktop integration** — Launch at login, use a global shortcut, and follow the system theme.
- **Fast refresh** — Cached values appear immediately while providers refresh in the background.

## Privacy

Quotametro runs locally: no account, cloud backend, analytics, or telemetry. It contacts only the providers you use, to read their usage. API keys added in the app are kept in the operating system's credential store.

## Documentation

- [Provider guides](docs/providers/): sign-in, metrics, and troubleshooting for each provider.
- [Contributing](CONTRIBUTING.md): development setup, checks, and the pull request workflow.
- [Releasing](docs/releasing.md): signing setup and the release process.
- [Security](SECURITY.md): how to report a vulnerability privately.

## License

The source code is available under the [MIT license](LICENSE). The Quotametro name and logo are
not covered by it: see [TRADEMARKS.md](TRADEMARKS.md) for how you can use them.

---

<p align="center">
  <sub
    >Quotametro started as a fork of
    <a href="https://github.com/deviffyy/OpenQuota">OpenQuota</a> by
    <a href="https://github.com/deviffyy">deviffyy</a>
    &middot; Maintained by <a href="https://github.com/starise">starise</a></sub
  >
</p>
