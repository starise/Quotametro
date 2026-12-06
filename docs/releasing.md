# Releasing Quotametro

Releases are built, smoke-tested and published by the **Release** workflow
(`.github/workflows/release.yml`). This document covers the one-time repository setup, cutting a
release, and recovering a failed one.

Quotametro has two independent trust layers:

- **Updater signatures** are always required. Every updater artifact is signed with a
  project-generated key and verified against the public key bundled in `src-tauri/tauri.conf.json`
  before publication. No paid certificate is needed.
- **Native operating-system signatures** (Windows Authenticode, macOS Developer ID and
  notarization) are opt-in, because they need externally provisioned certificates.

## One-time repository setup

### Protect the signing credentials

1. Create a GitHub environment named `release-signing`. Under **Deployment branches and tags**,
   allow the `main` branch and `v*` tags. See
   [GitHub's environment guide](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments).
2. Protect creation and updates of `v*` tags with a tag ruleset.
3. Store every signing secret below in `release-signing`, not at repository or organization scope.
   Keep the native-signing switches and the Windows signer subject as repository variables.

The **Validate release**, **Build and smoke** (Windows and Linux) and **Build and smoke macOS
Universal** jobs run in `release-signing`. The jobs that create and publish the GitHub release do
not.

### Updater key

| Kind               | Name                                 | Required                     |
| ------------------ | ------------------------------------ | ---------------------------- |
| Environment secret | `TAURI_SIGNING_PRIVATE_KEY`          | Always                       |
| Environment secret | `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Only if the key is encrypted |

The release stops in validation when `TAURI_SIGNING_PRIVATE_KEY` is missing.

### Native signing (optional)

Two repository variables switch native signing on:

- `ENABLE_WINDOWS_NATIVE_SIGNING`
- `ENABLE_MACOS_NATIVE_SIGNING`

Each accepts only the exact strings `true` or `false`; unset means `false`. With both off, the
workflow builds an unsigned Windows installer and an ad-hoc-signed, unnotarized macOS app.
Installation and startup smoke tests still run, but Authenticode, Gatekeeper and notarization
checks are skipped, and the workflow emits a warning. Updater signatures are unaffected.

#### Windows (SSL.com eSigner)

Set `ENABLE_WINDOWS_NATIVE_SIGNING` to `true` only after configuring:

| Kind                | Name                     |
| ------------------- | ------------------------ |
| Environment secret  | `ES_USERNAME`            |
| Environment secret  | `ES_PASSWORD`            |
| Environment secret  | `ES_CREDENTIAL_ID`       |
| Environment secret  | `ES_TOTP_SECRET`         |
| Repository variable | `WINDOWS_SIGNER_SUBJECT` |

The workflow signs with SSL.com CodeSignTool and requires a valid, timestamped Authenticode
signature whose subject matches `WINDOWS_SIGNER_SUBJECT`, on both the installer and the installed
executable. An invalid switch value or a missing secret or variable stops the whole release in
validation; it never falls back to an unsigned Windows build.

#### macOS (Developer ID)

Set `ENABLE_MACOS_NATIVE_SIGNING` to `true` only after configuring these environment secrets:

- `APPLE_CERTIFICATE`
- `APPLE_CERTIFICATE_PASSWORD`
- `APPLE_ID`
- `APPLE_PASSWORD`: an app-specific password for notarization, not the account login password.
- `APPLE_TEAM_ID`

The DMG is a direct download, so the certificate is a Developer ID Application certificate, not an
App Store Distribution certificate. When enabled, the smoke test requires the expected team
identity, hardened runtime, secure timestamp, Gatekeeper approval and a valid notarization staple.
An invalid switch value or a missing secret fails the macOS job instead of falling back to ad-hoc
signing; the release then ships without a new macOS package (see
[macOS packages](#macos-packages)).

## Cutting a release

Release tags have the form `vMAJOR.MINOR.PATCH` with no leading zeros and no suffix, for example
`v0.2.0`. Any other `v*` tag fails validation.

1. **Bump the version.** Set the same version in `package.json`, `src-tauri/tauri.conf.json` and
   the `[package]` section of `src-tauri/Cargo.toml`, then refresh `src-tauri/Cargo.lock` (for
   example with `cargo check --manifest-path src-tauri/Cargo.toml`), because the Rust checks run
   with `--locked`. `pnpm verify:versions` fails when the three versions differ.
2. **Update the changelog.** Add the release's user-facing changes to `CHANGELOG.md` at the
   repository root. The file does not exist yet
   ([#19](https://github.com/starise/Quotametro/issues/19) adds it); until then, skip this step.
3. **Merge to `main`** through a pull request, with `pnpm verify` passing.
4. **Tag the merged commit on `main` and push the tag:**

   ```sh
   git tag v0.2.0
   git push origin v0.2.0
   ```

   The push starts the **Release** workflow. You can also start it manually from `main` with the
   existing tag as input.

The workflow then:

1. **Validates** that the tag is well formed, exists and is reachable from `main`; that it matches
   the application version (`scripts/verify/verify-versions.js <tag>`); that the signing policy and
   credentials are consistent; and that `pnpm verify` passes.
2. **Creates a draft release** titled `Quotametro <version>`, with GitHub-generated notes below a
   fixed introduction. If a draft for the tag already exists, it reuses it; if a published release
   exists, it stops.
3. **Builds and smoke-tests** each package and uploads it with its updater signature to the draft:

   | Platform      | Packages                      |
   | ------------- | ----------------------------- |
   | Windows x64   | NSIS installer                |
   | Windows ARM64 | NSIS installer                |
   | Linux x64     | `.deb` and AppImage           |
   | Linux ARM64   | `.deb` and AppImage           |
   | macOS         | Universal DMG and app archive |

4. **Verifies and publishes.** Once every Windows and Linux job has succeeded, it verifies all
   updater signatures with the bundled public key, writes `latest.json` (and `latest-macos.json`
   when available), checks that the tag still points at the validated commit, publishes the
   release as latest and confirms the public downloads respond.

Publication is automatic: there is no manual approval step. Review the draft's notes while the
builds run, or edit the published release afterwards.

### macOS packages

The macOS build runs on an Intel runner and is not required for publication. The release includes
macOS only when the DMG smoke test and the updater signature verification succeed. Otherwise
Windows and Linux are still published, and the previous release's `latest-macos.json` is carried
forward unchanged, so Mac users stay on the last verified version. Before the first verified Mac
package, there is no macOS manifest.

## Recovering a failed release

- **Transient failure** (runner, network): use **Re-run failed jobs** on the original run.
- **Changed signing policy, or a draft asset to replace:** start a full **Release** run from `main`
  with the same tag. It reuses the draft, and every package is built and smoke-tested again.
- **Wrong version or a code fix needed:** delete the draft release and the tag (the tag ruleset must allow it), fix the problem on
  `main`, and tag again. A tag that moves after validation stops publication.
- **Already published:** reruns never change a published release. Ship the fix as a new patch
  version.

**CI** and **macOS CI** run the code checks on pull requests and pushes to `main`; only
**Release** builds packages. To run the macOS checks manually, start **macOS CI** and choose
`macos-26-intel` for Intel, or `macos-26` or `macos-15` for Apple Silicon.
