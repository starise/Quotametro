## Agent skills

### Issue tracker

For GitHub issues and specs, read [the tracker instructions](docs/agents/issue-tracker.md).

### Triage labels

When applying a triage role, read [the label mapping](docs/agents/triage-labels.md).

### Domain docs

Before design or implementation, read [the domain documentation guide](docs/agents/domain.md).

## Checks

While working, run the checks for the area you changed:

- `pnpm check:web` after frontend changes.
- `pnpm check:rust` after Rust changes.
- `pnpm check:repo` after changes to versions, icons, Tauri commands, shared models, or providers.
- `pnpm test:e2e` after changes to browser interactions such as keyboard navigation, focus, or drag and drop.
  If Chromium is missing, install it with `pnpm exec playwright install --only-shell chromium`.

Run `pnpm check` before committing or opening a pull request.

## Commit workflow

When creating branches or drafting and creating commits, follow [the contribution policy](CONTRIBUTING.md) and use the `repo-commit` skill when available.
