# Contributing to Quotametro

Thanks for helping improve Quotametro. Bug reports, feature ideas, documentation fixes, and focused
pull requests are welcome.

By participating, you agree to follow the project [Code of Conduct](CODE_OF_CONDUCT.md).

## Project philosophy

Quotametro makes AI coding subscription usage and quota limits easy to understand without
interrupting the user's work. It aims for a clean design, fast performance, and a focused user
experience.

Work prioritizes stability: bug fixes, dependency and security updates, and compatibility with
evolving provider APIs and services. New features are welcome when they fit that purpose, follow
the existing architecture, and remain useful across the supported desktop platforms where
applicable. Prefer clear, maintainable solutions over unnecessary abstractions, dependencies, or
complexity. Keep changes small and focused; do not over-engineer. There is no fixed release
schedule.

## Before opening an issue

- Search existing issues and pull requests first.
- Use the latest Quotametro release when reproducing a bug.
- Include your operating system, architecture, Quotametro version, and affected provider.
- Never post credentials, access tokens, account identifiers, or unreviewed diagnostic logs.

Security vulnerabilities should not be reported in a public issue. Follow
[SECURITY.md](SECURITY.md) instead.

## Development setup

### Requirements

- Node.js 26 LTS
- pnpm 12.23.0
- Stable Rust toolchain with `clippy` and `rustfmt`
- [Tauri 2 platform prerequisites](https://v2.tauri.app/start/prerequisites/)

[`mise.toml`](mise.toml) pins these tools if you use [mise](https://mise.jdx.dev/).

### Run locally

```sh
git clone https://github.com/starise/Quotametro.git
cd Quotametro
pnpm install --frozen-lockfile
pnpm tauri dev
```

The Rust development profile keeps source locations in backtraces. For full debugger
information, set `CARGO_PROFILE_DEV_DEBUG=full`.

On Windows x64 with the MSVC toolchain, you can use the linker bundled with Rust.
Use a dedicated PowerShell terminal so LLD gets its own Cargo cache.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $PWD 'src-tauri\target\lld-dev'
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = Join-Path (rustc --print sysroot) 'lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe'
pnpm tauri dev
```

### Checks

Run the complete verification suite before submitting a pull request:

```sh
pnpm verify
```

It runs `pnpm verify:frontend` (version, brand, contract, and icon checks, lint, type checks, unit
tests, and the frontend build) and `pnpm verify:rust` (format, Clippy, and Rust tests). Run
`pnpm test:e2e` when you change browser interactions such as keyboard navigation, focus, or drag
and drop.

### Build

```sh
pnpm build:installer             # Windows
pnpm build:linux                 # Linux
pnpm tauri build --bundles dmg   # macOS
```

See [docs/releasing.md](docs/releasing.md) for release, updater, and native-signing requirements.

## Commit messages

Commit history is validated from the adoption baseline
`bce858c9` onward; earlier commits predate the policy.

- Keep each commit to one logical change. Use Conventional Commits with a
  lowercase type: `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`,
  `refactor`, `revert`, `style`, or `test`. Use a scope when it helps,
  reusing the scopes already in the history.
- Write an English imperative subject, normally starting lowercase and ending
  without a period. Aim for 50 characters after the prefix and cap the
  complete header at 72. Add a body when it adds context and wrap it at 72
  characters, keeping URLs and inseparable identifiers intact.
- A change is breaking when users must change how they call, configure, or
  depend on the project, for example by removing or renaming a public
  option. Mark it with `!` before the colon, a
  `BREAKING CHANGE: <description>` footer, or both. Separate the footer from
  preceding content with a blank line. `BREAKING-CHANGE:` is equivalent.
  Prefer both markers when the footer explains impact or migration.

## Branches and pull requests

Name branches `<type>/<short-description>` in lowercase kebab-case, using
the commit types above, for example `fix/hook-path-detection`. Start each
branch from the up-to-date default branch.

Keep each pull request to one focused change. Independent pull requests
proceed in parallel. A dependent one starts after the one it needs lands.

- Explain the problem and the chosen solution.
- Add or update tests when behavior changes.
- Include screenshots for visible interface changes.
- Keep platform-specific behavior working on Windows, macOS, and Linux where applicable.
- Do not include unrelated formatting, generated build output, credentials, or local configuration.

Squash-merge pull requests. Title each with a commit header that summarizes
the branch, using the type of its most significant change and `!` when any
change is breaking. The title becomes the header of the commit that lands,
so leave room within the cap for a suffix such as ` (#123)`. The description
becomes its body. When integrating locally, run `git merge --squash` and
commit with the same message.

By contributing, you agree that your contribution is licensed under the repository's
[MIT License](LICENSE).
