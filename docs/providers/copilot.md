# GitHub Copilot

Quotametro tracks the usage and quota information available for your GitHub Copilot account.

## What it tracks

| Metric       | Meaning                                                                    |
| ------------ | -------------------------------------------------------------------------- |
| Credits      | Included premium-request or AI-credit usage                                |
| Extra Usage  | Additional usage reported after the included allowance                     |
| Seat Credits | Credits used by your seat when GitHub reports a count without an allowance |
| Org Credits  | Organization-wide credit usage when billing access is available            |
| Org Spend    | Organization-wide additional spend when billing access is available        |
| Chat         | Chat quota for accounts where GitHub reports one                           |
| Completions  | Completion quota for accounts where GitHub reports one                     |

The available metrics depend on the Copilot plan and whether the account is managed by an
organization.

## Sign-in and local data

Signing in to Copilot in a supported editor is usually enough. You can also run `gh auth login`.
Quotametro uses the first token it finds, in this order:

1. Editor Copilot sign-ins in `apps.json` or `hosts.json` under `$XDG_CONFIG_HOME/github-copilot` or
   `~/.config/github-copilot`.
2. GitHub CLI's `hosts.yml` in `GH_CONFIG_DIR` when set, otherwise `$XDG_CONFIG_HOME/gh`,
   `%APPDATA%\GitHub CLI` on Windows, or `~/.config/gh`.
3. The output of `gh auth token`.
4. On macOS, the GitHub CLI entry in the Keychain.

Organization billing metrics require a GitHub token with access to the relevant organization's
billing information. These values describe the organization, not an individual seat.

## Troubleshooting

- **Sign in to GitHub Copilot** — sign in through your editor or run `gh auth login`.
- **GitHub token is invalid or expired** — run `gh auth login` again.
- **Copilot usage data is unavailable for this account** — the account has no Copilot access that
  GitHub reports usage for.
- **Some metrics show No data** — the account or plan may not expose those quota fields.
- **Organization metrics are missing** — confirm that the signed-in account can view organization
  billing.
