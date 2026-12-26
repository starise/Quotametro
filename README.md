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
  <strong
    >Desktop app to track limits, resets, and estimated spend across your AI coding tools.</strong
  >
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
  <img
    src="assets/quotametro-demo.gif"
    alt="Quotametro dashboard showing AI usage in light and dark themes"
    width="840"
  >
</p>

## Download

Get the latest version from the [releases page](https://github.com/starise/Quotametro/releases).

| Platform        | Architecture          | Package                            |
| :-------------- | :-------------------- | :--------------------------------- |
| **Windows**     | x64 / ARM64           | NSIS installer (`.exe`)            |
| **macOS** (11+) | Apple Silicon / Intel | Universal DMG (`.dmg`)             |
| **Linux**       | x64 / ARM64           | AppImage / Debian package (`.deb`) |

> [!IMPORTANT]
> The Windows and macOS installers are not code-signed yet, so SmartScreen or Gatekeeper may warn you. On macOS, approve the app in Privacy & Security. Quotametro verifies the signature of every update before installing it.

## Supported providers

[Claude Code](docs/providers/claude.md) &middot;
[Codex](docs/providers/codex.md) &middot;
[Cursor](docs/providers/cursor.md) &middot;
[Antigravity](docs/providers/antigravity.md) &middot;
[Copilot](docs/providers/copilot.md) &middot;
[Devin](docs/providers/devin.md) &middot;
[Grok](docs/providers/grok.md) &middot;
[OpenCode](docs/providers/opencode.md) &middot;
[OpenRouter](docs/providers/openrouter.md) &middot;
[Z.ai](docs/providers/zai.md) &middot;
[Kimi](docs/providers/kimi.md) &middot;
[MiniMax](docs/providers/minimax.md)

Most providers reuse the sign-in of their own app or CLI. OpenRouter, Z.ai, Kimi, and MiniMax need an API key, which you add in Customize. Each guide covers metrics, setup, and troubleshooting.

## Features

- **Tray or floating dashboard** — Open a compact popup or keep the panel on your desktop, with key metrics pinned to the system tray or macOS menu bar.
- **Usage history** — Review today, yesterday, and the last 30 days of token usage and estimated spend.
- **Pacing alerts** — See whether your current usage is likely to last until the next reset.
- **Custom layouts** — Reorder providers and metrics, hide rows, and choose what stays visible.
- **Desktop integration** — Launch at login, use a global shortcut, and follow the system theme.

## Privacy

Quotametro runs locally: no account, cloud backend, analytics, or telemetry. It contacts the providers you use to read their usage, and public sources for model prices and app updates. API keys added in the app are kept in the operating system's credential store.

## Documentation

[Contributing](CONTRIBUTING.md) &middot; [Releasing](docs/releasing.md) &middot; [Security](SECURITY.md)

## License

The source code is available under the [MIT license](LICENSE). The Quotametro name and logo are
not covered by it: see [TRADEMARKS.md](TRADEMARKS.md) for how you can use them.
