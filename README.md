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
  <a href="CONTRIBUTING.md#project-philosophy"
    ><img
      src="https://img.shields.io/badge/status-actively%20maintained-brightgreen"
      alt="Actively maintained"
    ></a
  >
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

Visit the [releases page](https://github.com/starise/Quotametro/releases) for available builds and release notes.

| Platform    | Architecture          | Package                            |
| :---------- | :-------------------- | :--------------------------------- |
| **Windows** | x64 / ARM64           | NSIS installer (`.exe`)            |
| **macOS**   | Apple Silicon / Intel | Universal DMG (`.dmg`)             |
| **Linux**   | x64 / ARM64           | AppImage / Debian package (`.deb`) |

Windows installers use the `_x64-setup.exe` or `_arm64-setup.exe` suffix. The macOS `_universal.dmg` requires macOS 11 or later. Linux builds are provided as `.AppImage` or `.deb` packages when available.

### Updates and signing

Every release signs its update payloads, and Quotametro verifies that signature before installing an update. Native Windows and macOS code signing is enabled per release, and each release's notes state whether its installers are natively signed.

> [!IMPORTANT]
> Builds without native signing may trigger Windows SmartScreen or macOS Gatekeeper warnings. On macOS, you may need to approve the app in Privacy & Security. Download Quotametro builds only from the [starise/Quotametro releases page](https://github.com/starise/Quotametro/releases).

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

Most providers use credentials already available on your computer. OpenRouter, Z.ai, Kimi, and MiniMax require API keys, which can be added in Customize and are stored in your operating system's credential store.

Codex subscription limits require a ChatGPT login and are not available in API-key-only sessions.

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

Quotametro runs locally, with no required account, cloud backend, analytics, or usage telemetry of its own. It communicates with supported providers as needed to retrieve usage information. API keys configured in the app are stored in the operating system's credential store.

## Documentation

- [Provider guides](docs/providers/) — sign-in sources, metrics, and troubleshooting for each provider.
- [CONTRIBUTING.md](CONTRIBUTING.md) — development setup, checks, builds, and the pull request workflow.
- [docs/releasing.md](docs/releasing.md) — release, updater, and native-signing process.
- [SECURITY.md](SECURITY.md) — private vulnerability reporting.

## Contributing

Bug reports, fixes, provider compatibility updates, and focused improvements are welcome.
[Open an issue](https://github.com/starise/Quotametro/issues) to report a bug or suggest an
improvement, and read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.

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
