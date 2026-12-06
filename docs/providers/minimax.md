# MiniMax

Quotametro tracks the Session and Weekly quotas of a MiniMax Token Plan.

## What it tracks

| Metric  | Meaning                                      |
| ------- | -------------------------------------------- |
| Session | Usage remaining in the rolling 5-hour window |
| Weekly  | Usage remaining in the weekly window         |

Plans without a weekly limit show Weekly with no usage, and responses without weekly data show only
Session.

## Setup

Create or view the Token Plan subscription key in the [MiniMax global console](https://platform.minimax.io/console/plan),
then add it in **Customize** in Quotametro. Saved keys are stored in the operating system's credential
store. Quotametro also reads `~/.config/quotametro/minimax.json` or `MINIMAX_API_KEY`; a key saved
in the app takes priority, then the file.

This provider uses MiniMax's global endpoint, `https://www.minimax.io/v1/token_plan/remains`. Use a
key from the global console; keys from the mainland China platform are a separate account system.

## Troubleshooting

- **Add a MiniMax API key** — add a MiniMax Token Plan key in Customize or provide it through a
  supported external source.
- **API key invalid** — check the key in the
  [MiniMax global console](https://platform.minimax.io/console/plan).
- **No active token plan** — subscribe to a Token Plan in the
  [MiniMax global console](https://platform.minimax.io/console/plan).
- **Usage unavailable** — check the connection and refresh again.
