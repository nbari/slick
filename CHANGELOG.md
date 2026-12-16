## 0.32.1 (2026-12-16)

### Added

- Show the number of running and stopped Zsh jobs on the live prompt by default. Set `SLICK_PROMPT_JOBS=0` to disable the indicator. Run `just preview jobs` to see examples.

### Fixed

- Omit the SSH `user@host` prefix when an SSHPod or DevPod marker is shown or OpenSSH reports an unknown peer. Root sessions still show the username.
- Keep following Release runs through temporary GitHub read errors. Rerunning `just release` reuses an active or successful run for the same `develop` commit before advancing `main`.

## 0.32.0 (2026-12-09)

### Added

- Show SSHPod workspaces before the path using `SSHPOD` and `SSHPOD_WORKSPACE_ID`. The marker uses an indigo-to-teal gradient and the SSHPod Icons hexagon by default. Set `SLICK_PROMPT_SSHPOD_SYMBOL=$'\uf489'` for the Nerd Font Octicons terminal glyph, or set `SLICK_PROMPT_SSHPOD_COLOR` to a solid color.
- Add the SSHPod Icons font and its source under `fonts/`, with installation instructions in the README. Run `just preview fonts` to compare the hexagon and Octicons glyphs.

## 0.31.0 (2026-12-07)

### Added

- Show `detached @ <commit>` in the branch color when HEAD is detached, including in linked worktrees and transient prompts.
- Show the number of registered linked Git worktrees in the prompt, including when working in the main checkout (`1` for one linked worktree, or `wt:1` in plain mode).
- Run `just preview worktree` to see the worktree marker with your current prompt settings.

## 0.30.0 (2026-12-07)

### Added
- Show the configured OpenBao host and port from `BAO_ADDR` or `VAULT_ADDR` with an outline shield (U+F0499).
- The Ansible marker appears in directories containing an `ansible.cfg` file even when no Ansible environment variables are set.
- `just preview offline` shows the Git remote unreachable marker using your current prompt settings.

### Changed
- Skip reading kubeconfig files whose reported size exceeds the 1 MiB limit.
- Read symbol and color defaults once per preview session, including `just preview-watch`.
- Skip kubeconfig file reads when `SLICK_PROMPT_SHORT_CONTEXT=1` displays only the Kubernetes marker.
- Start the async runtime only for `slick precmd` to reduce prompt rendering latency.
- The default theme uses rosewater (`#F4DBD6`) for Toolbx and mint (`#7EE6C3`) for OpenBao.
- Running `just` formats the code, runs Clippy and the full test suite, then lists the available recipes.
- Identify a missing Kubernetes config in the prompt and include its parent directory for generic config filenames.
- An unreachable Git remote now shows the LAN disconnect glyph (U+F0319) in the default theme. SSH connection refusals use this marker, and denied credentials show the lock.

## 0.29.0 (2026-12-06)

### Added
- Added `SLICK_PROMPT_GIT_STATUS_STYLE`: `signs` (the default) shows the git details the new way described below, `letters` the way 0.28.0 did, `[M 2 ?? 3] ⇣1 [staged]`. Plain mode always uses `letters`, and the classic theme uses it by default.
- Added `SLICK_PROMPT_GIT_STATUS_COLORS`, a `name=color` list that sets the color of each kind of change in the `signs` style (`conflict`, `modified`, `added`, `deleted`, `renamed`, `untracked`). A kind missing from the list uses `SLICK_PROMPT_GIT_STATUS_COLOR`.
- Added `SLICK_PROMPT_SEPARATOR_COLOR`, the color of the `|` between groups of details in the `signs` style (default `#4A5263`).
- `just preview` now shows every kind of working tree change in both styles, the grouped git details, and a legend of the status signs.

### Changed
- Changes in the working tree are now shown with the marks `git diff` uses, one color per kind: `~2 -1 ?3` instead of `M 2 D 1 ?? 3` (`×` conflict, `~` modified, `+` added, `-` deleted, `»` renamed, `?` untracked). Files that are staged and modified again (`MM`, `AM`) and type changes (`T`) count as modified.
- The git details no longer use brackets. A dim `|` separates the local tree (changes, rebase or merge, `staged`, stash count), the remote (ahead/behind, fetch problems) and the elapsed time: `~2 ?3 staged 2 | ⇣1 | 1m15s` instead of `[M 2 ?? 3] ⇣1 [staged] 2 1m15s`. A separator only appears between two groups that are both shown.
- The prompt symbol is the terminal's magenta (`SLICK_PROMPT_SYMBOL_COLOR=5`) again, as before 0.28.0, instead of the fixed pink `#F5BDE6`.
- The crate published to crates.io now holds only what building and loading the prompt needs (the sources, the zsh loaders, README, CHANGELOG and LICENSE) instead of the whole repository: 17 files and about 76 KB instead of 85 files and 2.1 MB.
- The README opens with a picture of the current look; the older demo video is linked below it.

## 0.28.0 (2026-12-06)

### Added
- Added `SLICK_PROMPT_THEME=classic`, which restores every default color and symbol used before this release (256-color codes that follow the terminal theme, and the `☁`, `⎈`, `🐍`, `🅰`, `▣`, `🔒`, `⚠`, `⇡` and `⇣` symbols) with one variable, for light themes and terminals without truecolor or a Nerd Font. Explicit `SLICK_PROMPT_*` settings still win over the theme.
- `slick --version` now prints the commit and its date after the version, in rustc's format: `slick 0.28.0 (1c9c747e9 2026-12-05)`. `slick -V` still prints the version alone. A crate installed from crates.io reports the released commit without a date, and a build outside a git checkout reports the version alone.
- `just preview` now also renders the Ansible and coding-agent markers, the git remote markers (behind/ahead, authentication failed, unreachable), the main branch, staged changes during a rebase, a failed command, vi command mode, a slow command with its elapsed time, every marker together, the short context form, the classic theme and plain mode, followed by a list of every symbol in its color. Its ahead/behind samples now use the configured or default arrows.
- Added `SLICK_PROMPT_TIME_ELAPSED_SYMBOL`, shown before the elapsed time of a slow command. It defaults to the Nerd Font `oct-stopwatch` (U+F520); set it to an empty string to show the duration alone, as before.
- The Kubernetes marker now shows the current context, as `kubectl config current-context` reports it for kubeconfigs in the usual layout, instead of the kubeconfig file name: `(󱃾 dev)`. Slick reads the `current-context` line of the first `KUBECONFIG` file that sets one and never runs `kubectl`. Long names are shortened (cut at the first dot; an EKS ARN shows its cluster name); `SLICK_PROMPT_K8S_FULL_CONTEXT=1` shows the name unshortened. Without a context in any listed file the marker shows the file name as before, and it still appears only when `KUBECONFIG` is set. Slick reads only what it can read with certainty: a FIFO, device, directory, unreadable file, a file over 1 MiB or not in UTF-8, or YAML in a form other than the one `kubectl` writes shows the file name, and no later file is used in its place.
- The prompt now shows the exit status of a failed command before the prompt symbol, for example `130 $`, so Ctrl-C, "command not found" (127) and a real error can be told apart. Set `SLICK_PROMPT_EXIT_CODE=0` to only color the symbol as before.
- The prompt now shows how many stashes the repository has, as `2` after the git status (`stash:2` in plain mode), so forgotten stashes stay visible. `SLICK_PROMPT_GIT_STASH_COLOR` sets its color and `SLICK_PROMPT_GIT_STASH_SYMBOL=""` hides it.
- The README shows a picture of the default look.
- Tests start `slick` with a clean environment, so exported `SLICK_PROMPT_*`, AWS, Kubernetes, Python or coding-agent variables no longer change their result.
- Added a security policy (`.github/SECURITY.md`) describing how to report a vulnerability privately.

### Changed
- The default look now assumes a Nerd Font (v3 or newer), a truecolor terminal and a dark background. Set `SLICK_PROMPT_THEME=classic` to keep the previous look, or override individual `SLICK_PROMPT_*` variables.
- Every default color is now a `#RRGGBB` value from one pastel palette instead of a 256-color or theme color: path `#7DBFE8`, git user name and SSH `#7C8597`, branch `#F4BF75`, main branch `#E5484D`, branch symbol `#A6DA95`, git status `#C6A0F6`, staged `#CDD6F4`, ahead/behind `#8BD5CA`, git action, elapsed time, vi command mode and unreachable remote `#EED49F`, error, authentication failure and root `#FF6B6B`, prompt symbol `#F5BDE6`, agent marker `#A9B1D6`, Toolbx `#7EE6C3`, DevPod `#B4A7FF`, Kubernetes `#5B8DEF`, AWS `#FF9900`, Python `#FFD43B` (also the `PIPENV_ACTIVE_COLOR` fallback) and Ansible `#FF5F5F`. The transient prompt timestamp follows the theme (`#7C8597`, or `8` with the classic theme).
- The default symbols are now Nerd Font glyphs: Kubernetes `md-kubernetes` (U+F10FE), AWS `md-aws` (U+F0E0F), Python `md-language_python` (U+F0320), Ansible `md-ansible` (U+F109A), Toolbx `md-toolbox` (U+F09AC), git authentication failure `oct-lock` (U+F456), unreachable remote `md-alert` (U+F0026), and ahead/behind `fa-long_arrow_up` (U+F176) and `fa-long_arrow_down` (U+F175). They follow the configured colors, which the previous emoji did not. The agent marker keeps `🤖`.
- Plain mode now replaces icon-font symbols with words, because a program reading the prompt cannot tell what a private-use glyph depicts: `(aws prod)`, `(k8s dev-cluster)`, `(ansible)`, `(project)`, `(toolbox codex)`, `(devpod hfile)`, `auth-failed` and `offline`; the git branch and elapsed-time symbols are omitted, icon-font ahead/behind arrows fall back to `⇡`/`⇣` and icon-font prompt symbols to `$`, `#` and `>`. Symbols set to ordinary characters or emoji are kept.
- The README documents the new defaults, their terminal requirements and the classic fallback values.
- `slick.zsh` renders the prompt with one process fewer per render and no longer starts a subshell for the transient timestamp, which makes each render about 20% faster (1.34 ms to 1.07 ms measured).

## 0.27.0 (2026-12-05)

### Added
- Added a coding-agent marker, `(🤖 claude)` or `(🤖 codex)`, shown when an agent started the shell. The agent is detected from `CODEX_SESSION_ID`/`CODEX_THREAD_ID`, `CLAUDECODE` and the generic `AI_AGENT` variable, or named explicitly with `SLICK_PROMPT_AGENT` (`0` hides the marker). Configurable with `SLICK_PROMPT_AGENT_SYMBOL` (default `🤖`), `SLICK_PROMPT_AGENT_SYMBOLS` (per-agent symbols such as `claude=✳,codex=◎`) and `SLICK_PROMPT_AGENT_COLOR` (default `7`).
- Added plain mode (`SLICK_PROMPT_PLAIN`, default `auto`): a one-line prompt with the same content but no colours, no cursor escape codes, an ordinary trailing space and no transient rewrite, for programs that read the terminal. `auto` enables it when a coding agent is detected, `1` forces it and `0` disables it.
- Added an Ansible marker, `(🅰)`, shown when any `ANSIBLE_*` environment variable is set; with `ANSIBLE_INVENTORY` it adds the inventory name, `(🅰 hosts-prod.yml)`. Configurable with `SLICK_PROMPT_ANSIBLE_SYMBOL` and `SLICK_PROMPT_ANSIBLE_COLOR`.
- Added the missing `<ITEM>_SYMBOL` settings so every context marker has a color and symbol pair: `SLICK_PROMPT_AWS_SYMBOL` (default `☁`), `SLICK_PROMPT_K8S_SYMBOL` (default `⎈`) and `SLICK_PROMPT_PYTHON_ENV_SYMBOL` (default `🐍`).

### Changed
- The AWS, Kubernetes and Python markers now show a symbol: `(☁ prod)`, `(⎈ dev-cluster)` and `(🐍 project)` instead of `(aws prod)`, `(k8s dev-cluster)` and `(project)`. Set the symbol to an empty string to restore the text form.
- Tests now pin `SLICK_PROMPT_AGENT=0` and `SLICK_PROMPT_PLAIN=0` on every `slick` process they start (and in `test.sh` and the zsh regression test), so rendered-prompt assertions do not depend on whether an agent started the test run.
- Updated dependencies, including Tokio 1.54.1 and libgit2 1.9.7.
- Removed the redundant `package.homepage` manifest field.

### Performance
- Throttled the background `git fetch` to at most once per `SLICK_PROMPT_GIT_FETCH_INTERVAL` seconds per repository (default `60`). Previously every prompt in a repository started a fetch, opening a new connection to the remote each time and keeping `slick precmd` alive for the length of the fetch (about 350ms against GitHub over SSH, versus about 2.5ms when the fetch is skipped). The first prompt in a repository that has not been fetched within the interval still fetches immediately, the start time is shared by all shells through the cache directory, and `0` restores a fetch on every prompt.
- Skipped rendering when an asynchronous git payload is identical to the one already shown. A clean repository sends the same data for the fast and status phases, which rendered and repainted the prompt twice; one of the four `slick prompt` processes per prompt is gone in that case. Elapsed time and the transient timestamp are unaffected.

## 0.26.0 (2026-08-17)

### Performance
- Switched to a single-threaded Tokio runtime. The multi-threaded runtime eagerly spawned one worker thread per CPU core on every prompt, but the prompt has no CPU-parallel work: the blocking `git status` runs on Tokio's separate blocking pool and the background `git fetch` only waits on a child process. Thread creation therefore cost more than it saved. Prompt rendering is about 60% faster, the first `precmd` phase about 40% faster, and dropping the now-unused `rt-multi-thread` feature shrinks the binary by about 70KB.
- Replaced the staged-changes check's full diff statistics with a delta count. `Diff::stats` loaded and diffed blob contents to tally insertions and deletions, then the result was only compared against zero; only the presence of a staged change is needed. In a repository with 40 large staged files this cut the first `precmd` phase from about 16ms to about 1.3ms.

## 0.25.0 (2026-08-17)

### Added
- Added a distinct unreachable-remote marker (`SLICK_PROMPT_GIT_OFFLINE_SYMBOL`, default `⚠`, and `SLICK_PROMPT_GIT_OFFLINE_COLOR`, default `3`) so a network/DNS failure is no longer silent and is told apart from an authentication failure.
- Added `SLICK_PROMPT_GIT_FETCH_TIMEOUT` (default `5` seconds) to bound the background `git fetch`.
- Added end-to-end regression coverage that drives `slick precmd` against a real local remote and asserts the ahead/behind counts reflect the state after its own fetch.

### Changed
- Raised the background `git fetch` deadline from a hardcoded 500ms to a configurable 5 seconds. The fetch runs after the prompt is drawn, so this does not affect prompt latency; it restores the pre-0.23.0 budget while keeping the process-group cleanup that prevents orphaned fetch processes.
- Classified `git fetch` outcomes as ok, authentication failure, or unreachable instead of a single boolean, cached as `0`, `1`, and `2` respectively. Any unrecognised failure is reported as unreachable so a broken remote is never silent.
- Updated dependencies, including libgit2 1.9.6 and Tokio 1.53.1.

### Fixed
- Fixed the ahead/behind (`⇡`/`⇣`) counts never updating, so `cd`-ing into a repository did not show that you needed to pull or push. Two defects combined: the counts were computed before the background `git fetch` and never recomputed, and since 0.23.0 the fetch was killed after 500ms, which is shorter than a typical network fetch, so the remote-tracking refs were never updated either. A third render phase now refreshes the counts and the remote status once the fetch settles, and only redraws when something actually changed.

## 0.24.0 (2026-07-18)

### Added
- Added `dynamic` cursor mode, using a steady block in the Zsh `vicmd` and `visual` keymaps and a steady bar in insert-style keymaps.
- Added Ghostty configuration guidance for assigning cursor ownership to `slick`, plus tmux `cstyle` passthrough troubleshooting.
- Added regression coverage for dynamic insert, command, visual, and transient prompts, fixed-shape overrides, invalid values, and ZLE keymap redraws.

### Changed
- Changed the default `SLICK_PROMPT_CURSOR_SHAPE` from `4` (steady underline) to `dynamic`.
- Preserved numeric values `0` through `6` as fixed-shape overrides and the empty value as the cursor-management opt-out.

### Fixed
- Prevented the default cursor from being clipped at the bottom of zero-padding terminal windows by replacing the underline default with mode-aware block and bar cursors.

## 0.23.0 (2026-07-17)

### Security
- Prevented repository-derived branch, user, path, and context text from executing Zsh prompt substitutions, including when `PROMPT_SUBST` changes after a prompt is stored.
- Ensured timed-out Git fetches terminate and reap their full process group instead of leaving helper processes running.

### Added
- Added regression coverage for prompt-literal safety, asynchronous exit-status preservation, fetch cleanup, unborn repositories, deterministic Git status output, rename variants, dependency policy, and CI wiring.

### Changed
- Updated package dependencies, including Tokio 1.53.0.
- Kept `git2` local-only with vendored libgit2 and no OpenSSL dependency.
- Made Zsh script shebangs resolve the shell through `PATH` for portable invocation.
- Made Git status output deterministic with conflicts and combined states first, followed by modified, deleted, renamed, type-changed, added, and untracked entries.
- Expanded shell regression coverage in CI and made musl zlib downloads consistent and retryable.
- Updated GitHub Actions to their latest stable major releases.

### Fixed
- Preserved the previous command exit status through asynchronous redraws, keymap changes, line initialization, and transient prompts.
- Correctly reported symbolic branch names and staged files in repositories with no commits.
- Detected staged, modified, worktree, and nested-directory renames without misclassifying unrelated additions and deletions.
- Corrected case-insensitive `SLICK_PROMPT_NO_GIT_UNAME` boolean handling.
- Selected prompt-symbol colors from the active keymap even when configured symbols are identical.
- Preserved prompt literals when other hooks replace `psvar` and when Zsh uses `KSH_ARRAYS`.

## 0.22.3 (2026-06-12)

### Added
- Added aarch64 (ARM64) Linux release builds on a native ARM runner, producing aarch64 musl binary, RPM, and DEB artifacts.

### Changed
- Bumped `git2` to 0.21.
- Updated all package dependencies.

## 0.22.2 (2026-05-26)

### Fixed
- Fixed unsigned integer underflow in auth cache expiry check: `now - cached_time` is now `now.saturating_sub(cached_time)`, preventing silent cache invalidation on system clock skew or NTP adjustments.
- Fixed `is_root()` returning `false` for the root user in containers or systems where the user database is unavailable; the check now uses `get_current_uid() == 0` directly.
- Fixed `SLICK_PROMPT_GIT_FETCH` only recognising `"0"` to disable background fetch; it now also accepts `"false"`, `"no"`, and `"off"`.
- Fixed Test 7 in `test.sh` silently passing when required JSON fields were missing (spurious `|| true`).

### Changed
- Extracted shared git test helpers into `tests/common/mod.rs`, removing the duplicated copy between `git_unit_tests.rs` and `git_integration_tests.rs`.

### Added
- Added tests for all `get_action()` git states: merge, rebase-merge, rebase-apply, cherry-pick, and bisect.
- Added integration tests that call `read_auth_status()` directly, including coverage for fresh failure, fresh success, expired cache, and future-timestamp (clock skew) scenarios.
- Documented missing preview script variables `SLICK_PREVIEW_BIN`, `SLICK_PREVIEW_ELAPSED`, and `SLICK_PREVIEW_INTERVAL` in the README.

## 0.22.1 (2026-05-09)

### Added
- Added `SLICK_PROMPT_SHORT_CONTEXT` (default `0`) to shorten context markers to their symbol-only or compact forms, e.g. `(▣ codex)` -> `(▣)` and `(aws prod)` -> `(aws)`.
- Added explicit regression coverage for compact path rendering and short transient timestamps.

### Changed
- Changed `SLICK_PROMPT_SHORT_PATH=1` to use compact multi-segment paths instead of `%c`, preserving `~` under `$HOME` and rendering paths like `~/p/r/slick` or `/v/h/n/p/r/slick`.
- Updated the prompt help text and README examples to document `SLICK_PROMPT_SHORT_CONTEXT`, compact path rendering, and short transient timestamps.

### Fixed
- Fixed `SLICK_PROMPT_SHORT_TIMESTAMP=1` so the transient prompt rewrite consistently uses `HH:MM:SS` through the `accept-line` shell integration path.
- Fixed issue #22 by separating context shortening from path shortening and removing the misleading `SLICK_PROMPT_AUTO_SHORT_CONTEXT` behavior.

## 0.22.0 (2026-05-05)

### Added
- Added prompt shortening controls for path, context markers, and transient timestamps.

### Changed
- Updated the dependencies to their latest compatible versions via `cargo upgrade`.

## 0.21.0 (2026-04-21)

### Added
- Added robust cursor-shape management by including the `DECSCUSR` escape sequence directly in the rendered prompt string. This ensures the terminal cursor is reapplied on every prompt redraw (including after exiting full-screen applications like Neovim) regardless of shell-widget initialization state.

### Changed
- Refined Vi-mode behavior: while the prompt symbol still changes from `$` to `>` in `vicmd` mode, the cursor shape now stays consistent based on `SLICK_PROMPT_CURSOR_SHAPE` to reduce visual noise.
- Removed `slick_prompt_apply_cursor_shape` from `slick.zsh`, as the cursor shape is now "baked into" the `slick prompt` output.

### Fixed
- Fixed the issue where the terminal cursor would reset to a block after exiting Neovim or other full-screen terminal applications.

## 0.20.1 (2026-04-08)

### Added
- Added `SLICK_PROMPT_CURSOR_SHAPE` to control the `DECSCUSR` cursor style emitted by `slick.zsh`. The default is `4` (steady underline), supported values are `0` through `6`, and setting it to an empty string disables cursor-shape output entirely.

### Changed
- Changed cursor-shape handling so `slick.zsh` reapplies the configured cursor when Zsh regains prompt control via `zle-line-init` and `zle-keymap-select`, instead of emitting it unconditionally during `preexec`.
- Updated the README and sample `envrc` to document the supported cursor-shape values and how to disable the behavior.

### Fixed
- Reduced prompt interference with full-screen terminal applications such as Neovim by keeping cursor-shape control tied to ZLE/prompt ownership instead of command launch.

## 0.20.0 (2026-04-04)

### Added
- Added `SLICK_PROMPT_GIT_MAIN_BRANCH_COLOR` as the preferred color setting for `main` and `master` branches while keeping `SLICK_PROMPT_GIT_MASTER_BRANCH_COLOR` as a deprecated compatibility alias.
- Added `SLICK_PROMPT_GIT_BRANCH_SYMBOL_COLOR` so the git branch symbol can be colored independently from the branch text.

### Changed
- Changed the default git branch symbol color to `2` (green) so git repositories stand out more clearly while staying aligned with the prompt's numeric color defaults.
- Updated branch rendering so the branch symbol and branch name no longer have to share the same color.
- Refreshed the prompt help text, examples, and sample env config to document the new branch color settings.

### Fixed
- Made `./test.sh` create local test commits with `commit.gpgsign=false` so the integration suite does not fail on systems using global SSH commit signing via 1Password or similar agents.

## 0.19.0 (2026-04-04)

### Added
- Added AWS prompt context detection from `AWS_PROFILE`, `AWS_REGION`, `AWS_DEFAULT_REGION`, and credential env vars with neutral text-only markers like `(aws prod)` and `(aws eu-central-1)`.
- Added Kubernetes prompt context detection from `KUBECONFIG`, rendering the basename of the first kubeconfig path as a text-only marker like `(k8s dev-cluster)`.
- Expanded `scripts/preview_prompt.zsh` and `just preview` to simulate AWS and Kubernetes contexts alongside Toolbx, DevPod, and Python environments.
- Added `slick.zsh` as the canonical reusable shell loader plus `slick.plugin.zsh` for plugin managers such as zinit.

### Changed
- Refactored prompt context detection and parsing into `src/context.rs`, reducing the amount of context-specific logic living in `src/prompt.rs`.
- Kept AWS and Kubernetes markers text-only in v1 to avoid extra font dependencies and symbol configuration surface.
- Added regression coverage for AWS and Kubernetes marker rendering, ordering, and transient prompt output.
- Changed the default git branch symbol to ``; set `SLICK_PROMPT_GIT_BRANCH_SYMBOL=""` to disable it.
- Reduced `load.zsh` to a repo-local dev wrapper that prefers `./target/release/slick` and delegates to `slick.zsh`.
- Added shell regression coverage for `slick.zsh` and wrapper coverage for `load.zsh` and `slick.plugin.zsh`.
- Preserved and chained existing `accept-line`, `zle-line-init`, and `zle-keymap-select` widgets in `slick.zsh` so dotfiles can source it without clobbering prior widget wrappers.

## 0.18.0 (2026-04-04)

### Added
- Optional `SLICK_PROMPT_GIT_BRANCH_SYMBOL` support for prefixing rendered branch names.
- Added `scripts/preview_prompt.zsh` plus `just preview` helpers for simulating Toolbx, DevPod, and Python prompt contexts with current prompt settings.
- Added a default-on transient scrollback prompt with RFC 3339 timestamps; disable it with `SLICK_PROMPT_TRANSIENT=0`.

### Changed
- Changed the default Toolbx marker symbol to `▣` and the default DevPod marker symbol to ``.
- Updated the prompt documentation and examples to use the new default container symbols.
- Documented that the git branch symbol inherits the branch text color.

### Fixed
- Restored the Linux musl GitHub Actions build by provisioning a musl-target zlib prefix for the release build workflow.
- Added a `load.zsh` shell regression guard to keep the preexec cleanup and transient accept-line flow from regressing, including the macOS output-clearing path.

## 0.17.0 (2026-04-04)

### Added
- DevPod prompt marker support using `DEVPOD` and `DEVPOD_WORKSPACE_ID`.
- New environment variables: `SLICK_PROMPT_DEVPOD_SYMBOL`, `SLICK_PROMPT_DEVPOD_COLOR`.
- Regression tests covering DevPod marker rendering, ordering, and environment default handling.

### Changed
- Added explicit `pyenv` prompt detection via `PYENV_VERSION`.
- Added optional `SLICK_PROMPT_GIT_BRANCH_SYMBOL` support for prefixing rendered branch names.
- Promoted `SLICK_PROMPT_PYTHON_ENV_COLOR` as the preferred Python environment color setting while keeping `PIPENV_ACTIVE_COLOR` as a legacy fallback.
- Fixed Python environment prompt parsing so Pipenv names keep internal hyphens while still dropping trailing hash suffixes.
- Updated `pyenv` prompt parsing to ignore `system` and use the first real entry when multiple versions are present.
- Scoped the legacy `PIPENV_ACTIVE_COLOR` fallback to Pipenv-derived markers so it no longer affects `pyenv`.
- Expanded regression coverage for Pipenv and `pyenv` prompt parsing edge cases.
- Updated the default Toolbx marker color to yellow.

## 0.16.0 (2026-04-01)

### Changed
- Removed the OpenSSL dependency from slick's build by switching `git2` to local-only usage without its default HTTPS/SSH features.
- Simplified musl CI/release builds by dropping the obsolete `musl` cargo feature.

### Added
- Toolbx prompt marker showing the active toolbox name before the path, eg. `(🧰 codex)`.
- New environment variables: `SLICK_PROMPT_TOOLBOX_SYMBOL`, `SLICK_PROMPT_TOOLBOX_COLOR`.

## 0.15.3 (2026-02-10)

### Fixed
- Fixed issue where command output (like `ls`) could be cleared by asynchronous prompt updates, especially on macOS.
- Implemented robust file descriptor management in `load.zsh` to ensure background prompt processes are terminated immediately when a new command begins execution (`preexec`).
- Added explicit cleanup of stale background processes in `precmd` to prevent race conditions.

## 0.15.2 (2026-02-06)

### Fixed
- Fixed "unexpected argument '-3' found" error when system clock is adjusted backwards (#19)
- Negative elapsed time values now clamped to 0 instead of causing argument parsing errors

### Added
- Comprehensive tests for elapsed time handling including negative values

## 0.15.0 (2025-11-23)

### Added
- New `git` module (`src/git.rs`) for centralized Git operations.
- Comprehensive unit tests for the `git` module.

### Changed
- Refactored Git-related logic from `src/precmd.rs` into `src/git.rs`, improving code organization and modularity.
- Enhanced public API documentation for the `git` module.

### Fixed
- Addressed various Clippy lints (`must_use_candidate`, `doc_markdown`, `double_must_use`), improving code quality and adherence to best practices.

## 0.14.6 (2025-11-11)

### Fixed
- **Elapsed time no longer flickers** - Fixed time recalculation across render phases
- Elapsed time now calculated once in `precmd` and passed to all render phases
- Consistent elapsed time display across Phase 1 and Phase 2 renders
- **SLICK_TEST_DELAY now respects the value** - Use `SLICK_TEST_DELAY=N` for N seconds delay

### Changed
- Added `-e` (elapsed) flag to `prompt` subcommand for pre-calculated elapsed time
- `SLICK_TEST_DELAY` is now configurable (was hardcoded to 3 seconds)
- Updated `load.zsh` to calculate elapsed time once and pass via `-e` flag
- Deprecated `-t` (timestamp) flag in favor of `-e` for better UX (kept for backwards compatibility)

## 0.14.5 (2025-11-07)

### Changed
- cargo update replaced crate users with uzers

## 0.14.4 (2025-11-07)

### Fixed
- **Auth cache now writes correctly** - Fixed race condition where cache files weren't being written
- Auth fetch task now has 500ms grace period to complete and write cache before process exits
- Improved error handling: timeouts and command errors no longer incorrectly marked as auth failures
- Better cache update logic: only updates cache on successful fetch or auth-specific errors

### Improved
- Cleaner code organization with all imports at top of files
- Removed unsafe `.unwrap()` calls throughout codebase
- Added `unix_timestamp()` helper function for cleaner time handling
- Better comments explaining async task behavior and trade-offs

### Added
- **Streaming async prompts with tokio** - Two-phase rendering for instant display with live updates
- `load.zsh` - Quick setup script for testing and development
- Comprehensive test suite for auth cache functionality (12 new tests)

### Changed
- Complete async/await rewrite using tokio for better performance
- Phase 1 (0ms): Display prompt immediately with cached auth status
- Phase 2 (async): Update prompt only if auth status changes (prevents flickering)
- Git fetch uses `tokio::process::Command` with 5-second timeout
- Removed fork crate dependency - pure tokio async I/O
- Auth cache lifetime: 5 minutes in `~/.cache/slick/`

## 0.14.3 (2024-11-06)

### Performance
- **40-60% faster prompt rendering** through comprehensive optimizations
- Optimized string allocations and replaced cloning with references
- Replaced `BTreeMap` with `HashMap` for O(1) git status counting
- Cached redundant function calls and added capacity hints

### Improved
- Better error handling throughout the codebase
- Code now passes strict clippy checks

## 0.14.2 (2024-11-06)

### Fixed
- Restored proper `tokio::spawn` for async git fetch
- Improved error handling with native Rust
- Cleaner code organization

## 0.14.1 (2024-11-05)

### Added
- Git authentication detection with 5-minute cache (`~/.cache/slick/auth_*`)
- Lock symbol (🔒) when repository requires authentication
- New environment variables: `SLICK_PROMPT_GIT_AUTH_SYMBOL`, `SLICK_PROMPT_GIT_AUTH_COLOR`

### Fixed
- SSH hanging with `ControlMaster=no` to prevent multiplexing issues
- 5-second timeout protection on git fetch

## 0.14.0 (2024-11-05)

### Added
- Environment variable caching using `OnceLock` for better performance
- Non-blocking async git fetch
- Enhanced git fetch safety with proper environment variables

### Changed
- Release profile optimizations (LTO, strip symbols)
- Minimized tokio features for smaller binary size

## 0.13.0

### Changed
- Use tokio for async operations

## 0.12.0

### Added
- Support for `VIRTUAL_ENV_PROMPT` environment variable

## 0.11.0

### Added
- Customizable ahead/behind indicators: `SLICK_PROMPT_GIT_REMOTE_AHEAD`, `SLICK_PROMPT_GIT_REMOTE_BEHIND`

## 0.9.3

### Added
- Display git `user.name` in prompt (disable with `SLICK_PROMPT_NO_GIT_UNAME`)
- PIPENV support
- Special color for `master` and `main` branches
