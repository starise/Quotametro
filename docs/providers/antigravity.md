# Antigravity

Quotametro tracks the shared Gemini and Claude quota pools reported by Antigravity and the token
usage recorded by local Antigravity CLI conversations.

## What it tracks

| Metric                           | Meaning                                                    |
| -------------------------------- | ---------------------------------------------------------- |
| Session                          | Shared Gemini pool in the rolling 5-hour window            |
| Weekly                           | Shared Gemini pool in the weekly window                    |
| Gemini 4 Weekly                  | Separate Gemini 4 Argon limit in the weekly window         |
| Claude                           | Shared non-Gemini pool in the rolling 5-hour window        |
| Claude Weekly                    | Shared non-Gemini pool in the weekly window                |
| Today / Yesterday / Last 30 Days | Tokens and estimated spend from local conversation history |
| Usage Trend                      | Recent local usage over time                               |

Only the pools available to the signed-in account are shown.

Token counts are shown even when a model has no known price. Dollar amounts estimate what the
recorded tokens would cost at the model's API rates; they are not what Antigravity bills.

## Sign-in and local data

Sign in through Antigravity or run `agy`. No API key is required. Quotametro reads the quota from
the first source that answers:

1. A running Antigravity language server.
2. The `/usage` report of the signed-in CLI. This requires `agy` 1.1.11 or later on `PATH` and works
   with the CLI closed.
3. The Antigravity sign-in kept in the operating system's credential store. Quotametro renews the
   short-lived access token itself and never changes the stored sign-in.

Usage history comes from the SQLite conversation databases under
`~/.gemini/antigravity-cli/conversations/`. Quotametro also reads compatible databases under
`~/.gemini/antigravity/` (app) and `~/.gemini/antigravity-ide/` (IDE), but has only verified the CLI
format. Older `.pb` conversations and JSONL transcripts are not read, so they do not contribute to
history. Databases or records in an unsupported format are skipped with a warning.

## Troubleshooting

- **Not signed in** — open Antigravity or run `agy`, complete sign-in, then refresh Quotametro.
- **Sign-in expired** — authenticate again in Antigravity or with `agy`.
- **Google denied access** — the account cannot share its quotas with Quotametro. Run `/usage` in
  `agy` to view your limits.
- **Credentials could not be read** — reopen Antigravity so its stored sign-in can be restored.
- **Credentials are invalid** — sign in again in Antigravity or `agy`.
- **Usage temporarily unavailable** — wait briefly and refresh again.
- **No usage history** — use the Antigravity CLI; app and IDE conversations in the older `.pb`
  format are not counted.
