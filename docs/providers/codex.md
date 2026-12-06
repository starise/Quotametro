# Codex

Quotametro tracks Codex subscription limits and usage recorded by the Codex CLI.

## What it tracks

| Metric                           | Meaning                                                      |
| -------------------------------- | ------------------------------------------------------------ |
| Session                          | Usage remaining in the current session window                |
| Weekly                           | Usage remaining in the weekly window                         |
| Monthly                          | Usage remaining in the monthly window when it is reported    |
| Spark / Spark Weekly             | Model-specific limits when they are reported for the account |
| Extra Usage                      | Additional usage credits reported by Codex                   |
| Rate Limit Resets                | Available reset credits                                      |
| Today / Yesterday / Last 30 Days | Tokens, model usage, and estimated spend from local logs     |
| Usage Trend                      | Recent local usage over time                                 |

## Sign-in and local data

Sign in with the Codex CLI by running `codex` and choosing your ChatGPT account. Quotametro reads the
same `auth.json`: from `CODEX_HOME` when it is set, otherwise from `~/.config/codex` or `~/.codex`.
Codex manages renewal of the login; Quotametro never changes it. API-key-only sessions can produce
local usage history, but they cannot provide ChatGPT subscription limits.

When `cli_auth_credentials_store` in the Codex `config.toml` is `keyring` or `auto`, Quotametro also
reads the login Codex keeps for that `CODEX_HOME` in the macOS Keychain, Windows Credential Manager,
or Linux Secret Service. macOS may ask you to allow access. Quotametro only reads this entry and never
changes it. Logins kept in the encrypted Codex secrets storage, which Codex uses for keyring mode on
Windows by default, cannot be read; use file storage instead.

Spend history is calculated locally from the `sessions` and `archived_sessions` logs in `CODEX_HOME`
(each entry when it is a comma-separated list) or `~/.codex`. Compatible
Codex usage recorded by pi can also be included. Quotametro does not upload these local records.

## Troubleshooting

- **Not logged in** — run `codex`, sign in with ChatGPT, then refresh Quotametro.
- **Subscription usage unavailable** — replace an API-key-only login with a ChatGPT login.
- **Open Codex to renew your session** — open Codex, complete sign-in if it asks, then refresh
  Quotametro.
- **Codex auth data is invalid** — run `codex` and sign in again.
- **No local history** — check the active Codex data directory and the value of `CODEX_HOME`.
