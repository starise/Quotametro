# Releasing Quotametro

The **Release** workflow (`.github/workflows/release.yml`) builds, smoke-tests and publishes every
release. Quotametro has two independent trust layers:

- **Updater signatures** are always required. Every updater artifact is signed with a
  project-generated key and verified against the public key bundled in `src-tauri/tauri.conf.json`
  before publication. No paid certificate is needed.
- **Native operating-system signatures** (Windows Authenticode, macOS Developer ID and
  notarization) need paid certificates and are not set up yet; see [Signing](#signing).

## Signing

The updater private key is stored as the repository secret `TAURI_SIGNING_PRIVATE_KEY`. The
release stops in validation when it is missing.

Native signing is off: the Windows installers are unsigned, and the macOS app is ad-hoc signed and
not notarized. Installation and startup smoke tests still run.

## Cutting a release

Release tags have the form `vMAJOR.MINOR.PATCH` with no leading zeros and no suffix, for example
`v0.2.0`. Any other `v*` tag fails validation.

1. **Open the release pull request** from a clean working tree:

   ```sh
   pnpm release patch   # or minor, major
   ```

   It updates `main`, creates `chore/release-vX.Y.Z`, sets the version in `package.json`,
   `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and `src-tauri/Cargo.lock`, commits,
   pushes and opens the pull request with the GitHub CLI.
2. **Merge the pull request** once CI passes. The **Release tag** workflow then tags the merged
   commit and starts the **Release** workflow.

You can also tag a commit on `main` by hand and push the tag, or start **Release** manually from
`main` with an existing tag as input.

The workflow then:

1. **Validates** that the tag is well formed, exists and is reachable from `main`; that it matches
   the application version (`scripts/check/versions.js <tag>`); that the updater signing key is
   present; and that `pnpm check` passes.
2. **Creates a draft release** titled `Quotametro <version>`, with GitHub-generated notes below a
   fixed introduction. The notes list the pull requests merged since the previous release by
   title. If a draft for the tag already exists, it reuses it; if a published release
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

Publication is automatic. The release text on GitHub is the changelog: write the highlights in
the draft while the builds run, or on the published release. The app shows only the `feat`, `fix`, and
`perf` pull requests from the generated list, taken when the release is published.

### macOS packages

The macOS build runs on an Intel runner and is not required for publication. The release includes
macOS only when the DMG smoke test and the updater signature verification succeed. Otherwise
Windows and Linux are still published, and the previous release's `latest-macos.json` is carried
forward unchanged, so Mac users stay on the last verified version. Before the first verified Mac
package, there is no macOS manifest.

## Recovering a failed release

- **Transient failure** (runner, network): use **Re-run failed jobs** on the original run.
- **A draft asset to replace:** start a full **Release** run from `main`
  with the same tag. It reuses the draft, and every package is built and smoke-tested again.
- **Wrong version or a code fix needed:** delete the draft release and the tag, fix the problem on `main`, and tag again. A tag that moves after validation stops
  publication.
- **Already published:** reruns never change a published release. Ship the fix as a new patch
  version.

**CI** and **macOS CI** run the code checks on pull requests and pushes to `main`; only
**Release** builds packages. To run the macOS checks manually, start **macOS CI** and choose
`macos-15-intel` or `macos-26-intel` for Intel, or `macos-26` or `macos-15` for Apple Silicon.
