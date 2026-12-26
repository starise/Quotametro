# Contributing to Quotametro

Bug reports, fixes, provider compatibility updates, and focused improvements are welcome.

## Project philosophy

Quotametro makes AI coding usage and limits easy to read without interrupting your work.
Stability comes first: bug fixes, dependency and security updates, and keeping up with provider
API changes. New features are welcome when they serve that purpose, fit the existing architecture,
and work on every supported platform. Prefer the simple, maintainable solution over new
abstractions or dependencies. There is no fixed release schedule.

## Before opening an issue

- Search existing issues and pull requests first.
- Use the latest Quotametro release when reproducing a bug.
- Include your operating system, architecture, Quotametro version, and affected provider.
- Never post credentials, access tokens, account identifiers, or unreviewed diagnostic logs.

Report security vulnerabilities privately, as described in [SECURITY.md](SECURITY.md).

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
pnpm dev
```

The Rust development profile keeps source locations in backtraces. For full debugger
information, set `CARGO_PROFILE_DEV_DEBUG=full`.

On Windows x64 with the MSVC toolchain, you can use the linker bundled with Rust.
Use a dedicated PowerShell terminal so LLD gets its own Cargo cache.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $PWD 'src-tauri\target\lld-dev'
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = Join-Path (rustc --print sysroot) 'lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe'
pnpm dev
```

### Checks

Before opening a pull request, run:

```sh
pnpm check
```

It runs three groups, which you can also run on their own while you work:

- `pnpm check:repo`: version, brand, icon, and TypeScript–Rust contract checks. Run it after a
  version bump, after `pnpm icons`, or when you add a Tauri command or a provider.
- `pnpm check:web`: lint, type checks, unit tests, and the frontend build.
- `pnpm check:rust`: format, Clippy, and Rust tests.

Each passing step prints one line. The first failing step prints its output and stops the run.

Run `pnpm test:e2e` when you change browser interactions such as keyboard navigation, focus, or
drag and drop. `pnpm format` formats both the frontend and the Rust code.

### Build

```sh
pnpm bundle:windows
pnpm bundle:linux
pnpm bundle:macos
```

## Commit messages

- Keep each commit to one logical change. Use Conventional Commits with a
  lowercase type: `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`,
  `refactor`, `revert`, `style`, or `test`. Choose the type by what the
  change does, not by the file format. Use a scope when it helps, reusing
  the scopes already in the history.
- Write an English imperative subject, normally starting lowercase and ending
  without a period. Aim for 50 characters after the prefix and cap the
  complete header at 72. The header is usually enough. Add a body only for
  important context that the diff does not show, such as a reason given in
  the task. Never summarize the diff or invent a reason. Wrap the body at 72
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
branch from the up-to-date default branch. When the maintainer asks,
commit a change that needs no review, such as notes or planning, directly
to the default branch.

Keep each pull request to one focused change. Split off only parts that are
useful on their own. If only one change needs a test, doc, or refactor, keep
them in the same pull request. Independent pull requests proceed in
parallel. A dependent one starts after the one it needs lands.

- Explain the problem and the chosen solution.
- Add or update tests when behavior changes.
- Include screenshots for visible interface changes.
- Keep platform-specific behavior working on Windows, macOS, and Linux where applicable.
- Do not include unrelated formatting, generated build output, credentials, or local configuration.

Squash-merge pull requests. Title each with a commit header that summarizes
the branch, using the type of its most significant change and `!` when any
change is breaking. The title becomes the header of the commit that lands,
so leave room within the cap for a suffix such as ` (#123)`. The description
stays on the pull request for review. Explain briefly why the change is
needed if the title and diff do not make it clear. Mention a constraint or
rejected approach only if it explains a choice in this change. The
description must make sense without opening links. Never invent any of
this. The branch commits become the body of the commit that lands, so keep
each one a meaningful step. Before merging, fold fixups with
`git rebase --autosquash` and force push the branch, then merge without
editing the message. When integrating locally, run `git merge --squash` and
commit with the same title and the branch commit messages as the body.

By contributing, you agree that your contribution is licensed under the repository's
[MIT License](LICENSE).
