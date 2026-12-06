# Z.ai

Quotametro tracks quota information for the Z.ai GLM Coding Plan.

## What it tracks

| Metric  | Meaning                                                  |
| ------- | -------------------------------------------------------- |
| Session | Usage remaining in the plan's short window (under a day) |
| Weekly  | Usage remaining in the plan's longer window              |
| MCP     | MCP tool calls used against the monthly allowance        |

MCP is in the On Demand section.

## Setup

Add a Z.ai API key from **Customize** in Quotametro. Saved keys are kept in the operating system's
credential store. Quotametro also reads `~/.config/quotametro/zai.json` or
`~/.config/zai/key.json`, then `ZAI_API_KEY` or `GLM_API_KEY`; a key saved in the app takes
priority, then the files.

The key must belong to an account with an active GLM Coding Plan.

## Troubleshooting

- **Add an API key** — add a key in Customize or provide one through a supported external source.
- **API key invalid** — verify the key at [Z.ai API Keys](https://z.ai/manage-apikey/apikey-list).
- **No active GLM Coding Plan** — subscribe at [z.ai/subscribe](https://z.ai/subscribe) or confirm
  that the key belongs to the account with the plan.
- **Usage unavailable** — check the connection and refresh again.
