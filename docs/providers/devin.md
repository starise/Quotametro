# Devin

Quotametro tracks quota and balance information for the Devin account signed in on your computer.

## What it tracks

| Metric        | Meaning                                    |
| ------------- | ------------------------------------------ |
| Daily         | Usage remaining in the daily window        |
| Weekly        | Usage remaining in the weekly window       |
| Extra Balance | Additional usage balance reported by Devin |

Reset times are shown when Devin includes them in the account response.
If Devin hides the daily quota and does not report a separate weekly value, Quotametro uses the
remaining daily value for the Weekly row.

## Sign-in and local data

Sign in through the Devin app or run `devin auth login`. Quotametro checks:

- The Devin CLI's `devin/credentials.toml`: under `%LOCALAPPDATA%` on Windows or `$XDG_DATA_HOME`
  elsewhere, and in `~/.local/share` on every platform.
- The desktop app's `Devin/User/globalStorage/state.vscdb`: under `%APPDATA%` or `%LOCALAPPDATA%` on
  Windows, `~/Library/Application Support` on macOS, and `$XDG_CONFIG_HOME` or `~/.config` on Linux.

`QUOTAMETRO_DEVIN_CREDENTIALS_FILE` and `QUOTAMETRO_DEVIN_STATE_DB` replace these locations with a
specific file.

## Troubleshooting

- **Not logged in** — run `devin auth login` or sign in to the Devin app.
- **Login expired** — run `devin auth login` or sign in to the Devin app again, then refresh
  Quotametro.
- **Quota data is unavailable for this account** — the signed-in account does not expose quota data.
- **Could not reach Devin** — check the connection and try another refresh.
