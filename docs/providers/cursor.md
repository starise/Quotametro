# Cursor

Quotametro tracks plan usage from the Cursor account already signed in on your computer.

## What it tracks

| Metric                           | Meaning                                               |
| -------------------------------- | ----------------------------------------------------- |
| Total Usage                      | Overall plan usage for the current billing period     |
| Auto Usage                       | Usage assigned to Cursor's Auto model selection       |
| API Usage                        | API usage reported by Cursor                          |
| Extra Usage                      | On-demand usage when it is available for the account  |
| Requests                         | Included request usage for supported plans            |
| Credits                          | Remaining or available credits reported by Cursor     |
| Today / Yesterday / Last 30 Days | Tokens and estimated spend from Cursor's usage export |
| Usage Trend                      | Recent exported usage over time                       |

A unified account (Cursor, X and Grok merged) draws from one weekly included pool. Its Total Usage
row reads Weekly, shows that pool, and resets with it. Auto Usage, API Usage and Requests are not
shown for these accounts.

## Sign-in and local data

Sign in through the Cursor app or run `agent login`. Quotametro reads:

- The Cursor app session in `Cursor/User/globalStorage/state.vscdb` (under `%APPDATA%` on Windows,
  `~/Library/Application Support` on macOS, or `$XDG_CONFIG_HOME` or `~/.config` on Linux) or, on
  macOS, the Cursor Keychain entries.
- The Agent CLI login file: `%APPDATA%\Cursor\auth.json` on Windows, `~/.cursor/auth.json` on macOS,
  and `$XDG_CONFIG_HOME/cursor/auth.json` or `~/.cursor/auth.json` on Linux.

When both belong to the same account, Quotametro uses the token that expires later. It renews an
expiring app session and saves the new token where Cursor keeps it. It never writes the CLI login
file, which the CLI renews itself.

Recent history comes from Cursor's usage export. Exported data can arrive later than live account
usage, so spend and token totals may briefly lag behind the quota meters.

## Troubleshooting

- **Not logged in** — open Cursor and sign in, or run `agent login`.
- **Session or token expired** — sign in again with the affected account through Cursor or
  `agent login`, then refresh Quotametro.
- **No active Cursor subscription** — the signed-in account has no plan with usage to report.
- **Some metrics show No data** — Cursor returns different fields for different plans.
- **History is delayed** — wait for Cursor's usage export to update, then refresh Quotametro.
