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

Sign in with `agy`. No API key is required. Quotas have a single source: the `/usage` report of
the signed-in CLI, run headless. This requires `agy` 1.1.11 or later and works with the Antigravity
app closed. Quotametro searches `PATH` and, on macOS and Linux, `~/.local/bin`,
`/opt/homebrew/bin` and `/usr/local/bin`. Without a supported `agy` the card asks you to install
or update it and still shows token history.

Earlier releases could also ask a running Antigravity language server, or reuse the Antigravity
sign-in from the operating system's credential store to call Google's internal endpoints. Both were
removed: the [Antigravity terms](https://antigravity.google/terms) prohibit third-party software
from using its OAuth credentials, and the CLI is the supported interface. Quotametro never reads or
sends Antigravity credentials, and deletes the access token cache those releases wrote.

Usage history comes from the SQLite conversation databases under
`~/.gemini/antigravity-cli/conversations/`. Quotametro also reads compatible databases under
`~/.gemini/antigravity/` (app) and `~/.gemini/antigravity-ide/` (IDE), but has only verified the CLI
format. Older `.pb` conversations and JSONL transcripts are not read, so they do not contribute to
history. Databases or records in an unsupported format are skipped with a warning.

## Troubleshooting

- **Quotas need the Antigravity CLI** — install `agy`, or update it to 1.1.11 or later, then
  refresh.
- **Quotas could not be read** — run `agy`, complete sign-in, check that `/usage` works there,
  then refresh.
- **No usage history** — use the Antigravity CLI; app and IDE conversations in the older `.pb`
  format are not counted.
