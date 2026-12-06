# OpenRouter

Quotametro tracks account credits, balance, and spending through an OpenRouter API key.

## What it tracks

| Metric     | Meaning                                                                        |
| ---------- | ------------------------------------------------------------------------------ |
| Credits    | Lifetime spend against the total credits purchased                             |
| Balance    | Credits purchased minus spend; negative when overspent. Needs a management key |
| Today      | Spend with this key in the current day                                         |
| This Week  | Spend with this key in the current week                                        |
| This Month | Spend with this key in the current month                                       |
| Key Limit  | Limit assigned to the active API key, when present                             |

## Setup

Add an OpenRouter API key from **Customize** in Quotametro. Saved keys are kept in the operating
system's credential store. Quotametro can also read `~/.config/openrouter/key.json` or use
`OPENROUTER_API_KEY` or `OPENROUTER_KEY`; a key saved in the app takes priority, then the file.

Today, This Week, This Month and Key Limit are in the On Demand section.

## Key types

OpenRouter offers two kinds of API key, and they expose different data:

- **Management key** — create it from your OpenRouter account settings, as described in the
  [credits API reference](https://openrouter.ai/docs/api/api-reference/credits/get-remaining-credits).
  It can read the account's credits, so Quotametro shows Credits and Balance as well as the
  spend for the key.
- **Ordinary API key** — Quotametro can read this key's own spend (Today, This Week, This Month)
  and its Key Limit, but OpenRouter refuses the credits request (HTTP 403). The card then
  shows a notice that a management key is needed for the account balance.

Key spend is not the account balance: it only counts requests made with that key, while the
balance covers everything bought and spent on the account.

A balance below zero means the account has spent more than it bought. Quotametro shows the
negative amount, for example -$2.00 after spending 12 USD of 10 USD purchased. OpenRouter
blocks requests, including free models, while the balance is negative.

## Troubleshooting

- **Add an API key** — add a key in Customize or provide one through a supported external source.
- **API key invalid** — create or verify the key at [OpenRouter Keys](https://openrouter.ai/keys).
- **Account balance unavailable** — the key is not a management key; add one in Customize.
- **Key limit missing** — OpenRouter does not report a limit for every key.
- **Usage unavailable** — check the connection and refresh again.
