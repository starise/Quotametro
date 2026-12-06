# Grok

Quotametro tracks Grok allowance information and usage recorded by the Grok CLI.

## What it tracks

| Metric                           | Meaning                                               |
| -------------------------------- | ----------------------------------------------------- |
| Weekly                           | Weekly allowance remaining                            |
| Extra Usage                      | Pay-as-you-go availability reported by Grok           |
| Today / Yesterday / Last 30 Days | Tokens and estimated spend calculated from local logs |
| Usage Trend                      | Recent local usage over time                          |

Accounts that still use Grok's older billing model may not report a weekly pool, in which case the
Weekly row shows **No data**.

## Sign-in and local data

Sign in by running `grok login`. Quotametro reads `auth.json` and the usage log `logs/unified.jsonl`
from the Grok CLI's directory: `GROK_HOME` when it is set, otherwise `~/.grok`. When the access token
is about to expire, Quotametro renews it and writes the new token back to `auth.json`.

Spend history is estimated locally from Grok's usage log and is not uploaded by Quotametro.

## Troubleshooting

- **Not logged in** — run `grok login`, then refresh Quotametro.
- **Login invalid or expired** — run `grok login` again.
- **Refreshed credentials could not be saved** — check that `auth.json` in the Grok directory is
  writable.
- **No local history** — use Grok normally and check the active `GROK_HOME` directory.
- **Billing request failed** — check the connection and try another refresh.
