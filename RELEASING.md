# Releasing

Prepare the version on `sandbox`, promote the same commit to `develop`, and
choose when to publish with `just release`. GitHub creates the version tag when
the verified draft is published.

## Prepare and publish

Install Bash, Git, Just, jq, Cargo Edit (`cargo set-version`), and the GitHub CLI.
Authenticate `gh` for the release repository and configure a Git signing key
that GitHub recognizes. The `origin` fetch and push URLs must identify that same
GitHub.com repository.

1. Note user-visible changes under a `## Unreleased` heading at the top of
   `CHANGELOG.md` as you make them. Make the bump the last commit on `sandbox`
   when preparing a new version.

   ```sh
   git switch sandbox
   just bump                 # patch
   # just bump-minor         # minor
   # just bump-major         # major
   candidate=$(git rev-parse HEAD)
   git push origin "$candidate:refs/heads/sandbox"
   ```

   The bump first runs `just test` (Clippy, formatting check, release build,
   Rust tests, and the zsh integration tests) to verify the starting checkout.
   `cargo set-version` advances the release version, which the recipe checks
   against the existing tags. `cargo update` then resolves dependencies within
   the manifest's constraints and refreshes `Cargo.lock`. The `## Unreleased`
   heading in `CHANGELOG.md` becomes `## X.Y.Z (date)`; with nothing pending,
   a section noting the dependency update is added. A second `just test`
   checks the updated candidate before the recipe commits `Cargo.toml`,
   `Cargo.lock`, and `CHANGELOG.md` in one signed local commit. CI tests that
   same dependency snapshot.

2. Wait for Test & Build's **CI OK** on that `sandbox` SHA. Fast-forward
   `develop` to it.

   ```sh
   git push origin "$candidate:refs/heads/develop"
   ```

   Use the same full SHA if you resume in another shell. The regular push
   rejects a non-fast-forward update. A rebase or squash creates a new SHA
   that needs its own CI.

3. Wait for **CI OK** on the `develop` push. When you are ready to publish, run
   `just release`. It captures the remote `develop` SHA, checks the gate, and
   reuses a successful or active Release run for that SHA when GitHub lists
   one. Otherwise it dispatches the workflow and follows the returned run.
   The recipe retries temporary read failures while monitoring the run.
   Optional coverage can finish independently. After the Release run
   succeeds, the recipe checks the gate again and fast-forwards `main` to
   the released SHA.

![Release overview from a signed sandbox candidate to the tested SHA on main](.github/diagrams/releasing/overview.svg)

[D2 source](.github/diagrams/releasing/overview.d2)

<details>
<summary>Mermaid version</summary>

```mermaid
flowchart TD
    S["Prepare the candidate on sandbox<br/>Check, bump, update dependencies, and check again<br/>Push the signed commit and wait for CI OK"]
    D["Qualify the same SHA on develop<br/>Fast-forward develop and wait for CI OK"]
    R["Publish with just release<br/>Build and verify the draft<br/>Publish the release, creating the tag at that SHA<br/>Publish or verify the crate"]
    M["Promote the released SHA to main<br/>Recheck develop CI and fast-forward main"]
    S --> D --> R --> M
```

</details>

### What `just release` does

The [Release workflow](.github/workflows/release.yml) builds the static Linux
archives (x86_64 and aarch64), their `.rpm` and `.deb` packages, and the crate
using one resolved Rust version. It checks the file set, writes `SHA256SUMS`,
and attests the build. The release notes are that version's section of
`CHANGELOG.md`; a version without one is refused. Before publishing the draft
it checks the uploaded asset digests, the latest stable tag, and the crates.io
checksum if the version already exists there. It verifies the public tag and
downloaded files, then publishes or verifies the crate on crates.io.

![Release sequence showing the SHA-pinned dispatch, artifact publication, and final push to main](.github/diagrams/releasing/sequence.svg)

[D2 source](.github/diagrams/releasing/sequence.d2)

<details>
<summary>Mermaid version</summary>

```mermaid
sequenceDiagram
    actor O as Operator
    participant R as just release
    participant C as develop CI
    participant W as Release workflow
    participant M as main

    O->>R: Run when ready to publish
    R->>R: Capture remote develop SHA
    R->>C: Require CI OK for that SHA
    C-->>R: CI OK passed
    R->>W: Find the Release run or dispatch with expected SHA
    W-->>R: Return run ID
    R->>W: Follow the selected run ID
    W->>W: Guard, build, and verify draft
    W->>W: Publish release and tag
    W->>W: Verify assets and publish or verify the crate
    W-->>R: Release succeeded
    R->>C: Require CI OK again
    C-->>R: CI OK passed
    R->>M: Fast-forward to released SHA
```

</details>

After the first stable tag, each new release must be the next patch, minor, or
major version above the highest stable tag. For example, after `0.22.4` the
allowed versions are `0.22.5`, `0.23.0`, and `1.0.0`. Releasing `0.22.6`
requires `0.22.5` to be tagged first. Both the bump recipe and the workflow
enforce this sequence.

## When something fails

![Recovery paths for a CI refusal, a release job failure, or an interrupted push to main](.github/diagrams/releasing/recovery.svg)

[D2 source](.github/diagrams/releasing/recovery.d2)

<details>
<summary>Mermaid version</summary>

```mermaid
flowchart TD
    F{"Where did it stop?"}
    F -->|CI or guard| C["Inspect CI or the guard<br/>for the candidate SHA"]
    F -->|Release job| N{"Need a new commit?"}
    F -->|Release succeeded| V["Run just release again<br/>It checks the Release run and develop CI"]
    N -->|No| R["Fix the cause and rerun<br/>failed jobs on the original run"]
    N -->|Yes| T{"Version tagged?"}
    T -->|Untagged| K["Fix on sandbox<br/>Keep the version if still eligible"]
    T -->|Tagged| B["Fix on sandbox<br/>Bump as the last commit"]
    K --> Q["Push the candidate and wait for sandbox CI OK<br/>Fast-forward develop to that SHA and push<br/>Wait for develop CI OK and run just release"]
    B --> Q
    V --> M["Fast-forward main<br/>to the released SHA"]
```

</details>

- **CI or guard refused the release.** Check the workflow link and the SHA.
  Rerun failed CI jobs on the same push run for a transient failure. A source
  fix goes through `sandbox` and a fresh CI run.
- **The failure can be fixed on the same commit.** For a transient failure or
  a publishing settings fix, choose **Re-run failed jobs** on the original
  Release run. The retry uses the same SHA. It can replace its own incomplete
  draft before tagging or finish verifying and publishing after tagging.
- **The CLI exited or the push to `main` failed.** Run `just release` again
  while remote `develop` still points to the release candidate. It follows
  an active run or reuses a successful run and finishes advancing `main`.
  A dispatch made seconds earlier can take time to appear. The Release workflow
  runs one release at a time, and its version guard protects a version that an
  earlier run already tagged. If a run published the tag and then failed,
  rerun its failed jobs before retrying `just release`.
- **CI fails after `main` advances.** The GitHub release and crates.io package
  remain available at the released version. Rerun failed jobs
  for a transient failure. Ship any source fix in the next version.

### Fix the source and release again

1. Switch to `sandbox`, make the fix, run `just test`, and make a signed commit.
2. Keep the existing bump if that version is still untagged and eligible. If
   the version has a release tag, make the next bump the last commit on
   `sandbox`. A newer tag or unresolved crates.io checksum conflict can also
   require a different allowed version. Keep published tags in place.
3. Push `sandbox` and wait for **CI OK**. Fast-forward `develop` to that exact
   SHA and push it. Wait for `develop`'s own **CI OK**, then run `just release`
   when ready to publish.

If an earlier run left an incomplete draft for the same version, it belongs to
that run. Before starting a new run, confirm the earlier run has stopped and
remove its draft once you have verified that it is unpublished.

## Verify a download

Download the asset and `SHA256SUMS` from the release. Substitute your GitHub
repository and the downloaded asset's path in the commands below.

```sh
repo=OWNER/REPO
asset=path/to/downloaded-asset
sha256sum --check --ignore-missing SHA256SUMS
gh attestation verify "$asset" --repo "$repo" \
  --signer-workflow "$repo/.github/workflows/release.yml"
```

The release notes record the source SHA and the resolved Rust version.

## How this flow is wired

- `just bump`, `bump-minor`, and `bump-major` come from
  [`.justfiles/release.just`](.justfiles/release.just). The Justfile lists
  `CHANGELOG.md` in `RELEASE_BUMP_FILES`, and its `_release-bump-metadata`
  recipe calls [`changelog.sh`](.github/scripts/changelog.sh).
- `just release` runs [`release-develop.sh`](.github/scripts/release-develop.sh).
  It expects the `CI OK` job of the [Test & Build](.github/workflows/build.yml)
  push to `develop`.
- The build matrix in `release.yml`, the same targets in `build.yml`, and the
  expected file list in the release job ("Check the release files") must stay
  aligned. A test in `tests/release_consistency_tests.rs` checks this.
- `release.yml` must be on the default branch before the first dispatch.
  Bootstrap by fast-forwarding `main` to the first green `develop` SHA that
  contains it, then release from `develop` as usual.

The flow, the helper scripts, and the local actions come from
[cron-when](https://github.com/nbari/cron-when/blob/main/RELEASING.md). When
editing a diagram, update both versions and render its SVG from the D2 source.
For example, from the diagram directory run
`d2 --layout dagre --theme 0 --dark-theme 200 --pad 24 --scale 1 overview.d2 overview.svg`.

## Settings

- **Branches.** Make `main` the default branch. Require `CI OK` from GitHub
  Actions on `main`. (The older required check,
  `Build (linux, ubuntu-latest, x86_64-unknown-linux-musl)`, still exists so
  the switch can happen at any time.) Require signed commits and linear history on `main` and
  `develop`, and disallow force pushes and deletions. Permit the operator to
  fast-forward both branches directly. `develop` receives the candidate and
  then runs CI.
- **Tags and releases.** Protect stable version tags from updates and
  deletion and permit the release workflow to create them. Enable GitHub
  immutable releases where available.
- **Actions.** Use read-only defaults and grant write permissions to the jobs
  that need them. Environments used by the release must allow `develop`.
- **crates.io.** Configure Trusted Publishing for this repository and
  `release.yml` on the existing crate
  ([instructions](https://crates.io/docs/trusted-publishing)). Keep that
  workflow filename stable. No registry token is stored in the repository.
