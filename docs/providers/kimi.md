# Kimi

Quotametro tracks the quotas of a Kimi Code membership.

## What it tracks

| Metric  | Meaning                                                |
| ------- | ------------------------------------------------------ |
| Session | Usage remaining in the rolling 5-hour window           |
| Monthly | Usage remaining in the monthly total pool              |
| Weekly  | Legacy rolling 7-day pool, when Kimi reports the value |

Weekly is in the On Demand section.

## Setup

Create a Kimi Code API key in the [Kimi Code Console](https://www.kimi.com/code/console), then add
it in **Customize**. Quotametro also reads `~/.config/quotametro/kimi.json` or `KIMI_API_KEY`; a key saved in the app
takes priority, then the file.

Kimi Open Platform keys do not work: use a Kimi Code key.

Both international and mainland China accounts are supported without any setting. Quotametro tries
the international host (`api.kimi.ai`) first and, if it rejects the key, retries once on the China
host (`api.kimi.com`). The host that accepts a key is remembered until Quotametro restarts. A key
rejected by both hosts is reported as invalid.

## Troubleshooting

- **Add a Kimi API key** — add a Kimi Code key in Customize or provide it through a supported
  external source.
- **API key invalid** — create or verify the key in the [Kimi Code Console](https://www.kimi.com/code/console).
- **Usage unavailable** — check the connection and refresh again.
