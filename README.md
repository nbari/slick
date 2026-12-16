# slick - async ZSH prompt

[![crates.io](https://img.shields.io/crates/v/slick.svg)](https://crates.io/crates/slick)
[![Test & Build](https://github.com/nbari/slick/actions/workflows/build.yml/badge.svg)](https://github.com/nbari/slick/actions/workflows/build.yml)
[![codecov](https://codecov.io/gh/nbari/slick/graph/badge.svg?token=BJYTNUUJ5O)](https://codecov.io/gh/nbari/slick)

The default look, on a dark background with a Nerd Font (Monoid Nerd Font here):

![slick prompt examples: git status, Kubernetes, AWS, Python, Ansible, DevPod, a coding agent, a failed command and an authentication failure](.github/screenshots/prompt.png)

Run `just preview` to see every marker and symbol in your own terminal. An older [demo video](https://www.youtube.com/watch?v=ZFQ2bykpm6s) shows the asynchronous prompt at work, with the look slick had before 0.28.0.

## How to use

Install:

    cargo install slick

To install cargo:

    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

If in Linux you may need install this:

    apt install -y build-essential pkg-config

check your PATH `$HOME/.cargo/bin/slick`

### Quick Test (Development)

For quick testing or development:

```sh
# Build and test
cargo build --release
source load.zsh
```

`load.zsh` is the repo-local development wrapper. It prefers `./target/release/slick` and then sources [`slick.zsh`](slick.zsh).

### Production Setup

Source the reusable loader from your dotfiles:

```sh
source /path/to/slick/slick.zsh
```

`slick.zsh` is the canonical shell integration entrypoint. It:
- returns quietly in non-interactive shells
- honors `SLICK_PATH` if it is already set and executable
- otherwise resolves `slick` from `PATH` or `$HOME/.cargo/bin/slick`
- silently does nothing if the binary is not available

### Zinit

```sh
zinit light nbari/slick
```

Plugin managers can use [`slick.plugin.zsh`](slick.plugin.zsh), which simply delegates to [`slick.zsh`](slick.zsh).

### Dotfiles Example

If you already carry local `slick` customizations in your own `~/.zshrc` or `my-zsh.zsh`, keep the exports and replace the vendored loader block with one of these:

```sh
export SLICK_PROMPT_GIT_REMOTE_BEHIND=
export SLICK_PROMPT_GIT_REMOTE_AHEAD=
export SLICK_PROMPT_GIT_AUTH_SYMBOL=
source /path/to/slick/slick.zsh
```

```sh
export SLICK_PROMPT_GIT_REMOTE_BEHIND=
export SLICK_PROMPT_GIT_REMOTE_AHEAD=
export SLICK_PROMPT_GIT_AUTH_SYMBOL=
zinit light nbari/slick
```

If you already have your own `accept-line`, `zle-line-init`, or `zle-keymap-select` widgets, load them before `slick.zsh`. The loader preserves and chains existing widgets instead of replacing them.

### Cursor Shape Notes

`slick` emits a cursor-shape escape from the shell integration when Zsh regains control of the prompt. The default is `SLICK_PROMPT_CURSOR_SHAPE=dynamic`: `vicmd` and `visual` keymaps use a steady block, while insert-style keymaps use a steady bar. This makes the active editing mode visible and follows Ghostty's shell-integration convention.

With Zsh Vi keybindings and the default prompt symbols, dynamic mode looks like this:

| Action | Zsh keymap | Prompt and cursor | Meaning |
| --- | --- | --- | --- |
| Start typing or press `i` | `main` / `viins` | `$` + steady bar `│` | Insert text |
| Press `Esc` | `vicmd` | `>` + steady block `█` | Navigate or edit the command line |
| Press `v` from `vicmd` | `visual` | `$` + steady block `█` | Select text |

For example, pressing `Esc` changes `$` to `>` and the bar to a block. Pressing `i` changes both back. On each ZLE keymap change, `slick.zsh` redraws the prompt with the active keymap and Slick emits the matching `DECSCUSR` cursor-shape escape. The prompt-symbol change is configured independently with `SLICK_PROMPT_SYMBOL` and `SLICK_PROMPT_VICMD_SYMBOL`; `dynamic` controls only the terminal cursor shape and does not enable or change Zsh keybindings.

Set `SLICK_PROMPT_CURSOR_SHAPE` to a supported numeric value for a fixed shape, or set it to an empty string to disable cursor-shape output entirely.

If you want to manage it yourself with the `DECSCUSR` escape sequence (`\e[Ps q`), these values are commonly supported:

```sh
# 0  blinking block
# 1  blinking block (default)
# 2  steady block
# 3  blinking underline
# 4  steady underline
# 5  blinking bar (xterm)
# 6  steady bar (xterm)
```

#### Ghostty and tmux

Let `slick` be the only component that manages the shell-prompt cursor while keeping Ghostty's other shell-integration features enabled:

```ini
cursor-style = bar
cursor-style-blink = false
shell-integration-features = no-cursor
```

No `SLICK_PROMPT_CURSOR_SHAPE` override is needed for dynamic mode. If cursor shapes do not pass through tmux, ensure the outer Ghostty terminal advertises the `cstyle` feature:

```tmux
set-option -sa terminal-features ',xterm-ghostty:cstyle'
```

Fixed shapes remain available for compatibility:

```sh
export SLICK_PROMPT_CURSOR_SHAPE=4   # previous steady-underline behavior
export SLICK_PROMPT_CURSOR_SHAPE=6   # always use a steady bar
export SLICK_PROMPT_CURSOR_SHAPE=''  # let another integration own the cursor
```

A fixed numeric value keeps that cursor shape in every Zsh keymap. The prompt symbol can still change when entering or leaving `vicmd`.

## 🔤 Font Setup

**Seeing boxes (□) instead of symbols?** You need a Nerd Font. The default symbols and colors also expect a truecolor terminal with a dark background; see [Default look: Nerd Font and truecolor](#default-look-nerd-font-and-truecolor) for fallbacks.

**Quick fix:**
1. Download a Nerd Font: https://www.nerdfonts.com/font-downloads
   - Recommended: **Monoid Nerd Font** (clean, minimalist), JetBrainsMono Nerd Font, FiraCode Nerd Font
2. Install the font on your system
3. Configure your terminal to use it
4. Restart terminal

**Using Monoid Nerd Font?** Works great with slick's minimalist design!

**Don't want to install fonts?** Use Unicode or ASCII alternatives:
```bash
export SLICK_PROMPT_SYMBOL="→"    # Unicode arrow
# or
export SLICK_PROMPT_SYMBOL=">"    # ASCII
```

## Customizations

Slick can be customized using environment variables.

### Quick Start

```bash
# Disable git fetch for faster prompts (skips the background remote check)
export SLICK_PROMPT_GIT_FETCH=0

# Custom symbols
export SLICK_PROMPT_SYMBOL="❯"
export SLICK_PROMPT_VICMD_SYMBOL="❮"

# Custom colors
export SLICK_PROMPT_PATH_COLOR=blue
export SLICK_PROMPT_SYMBOL_COLOR=magenta
export SLICK_PROMPT_PYTHON_ENV_COLOR='#FFD43B'
export SLICK_PROMPT_DEVPOD_COLOR='#B4A7FF'
export SLICK_PROMPT_SSHPOD_COLOR='#2DD4BF'
export SLICK_PROMPT_AWS_COLOR='#FF9900'
export SLICK_PROMPT_K8S_COLOR='#5B8DEF'

# Toolbx marker
export SLICK_PROMPT_TOOLBOX_SYMBOL="▣"
export SLICK_PROMPT_TOOLBOX_COLOR=yellow

# Optional git branch prefix
export SLICK_PROMPT_GIT_BRANCH_SYMBOL=$'\ue0a0'
export SLICK_PROMPT_GIT_BRANCH_SYMBOL_COLOR=2
```

### All Environment Variables

#### General Settings
```bash
export SLICK_PROMPT_CMD_MAX_EXEC_TIME=5        # Max command time to display (seconds)
export SLICK_PROMPT_AGENT=                     # Agent name override (unset=detect, 0/false/no/off=hide)
export SLICK_PROMPT_AGENT_SYMBOL=🤖            # Coding-agent marker symbol
export SLICK_PROMPT_AGENT_SYMBOLS=             # Per-agent symbols, e.g. "claude=✳,codex=◎"
export SLICK_PROMPT_GIT_FETCH=1                # Enable git fetch (1=yes, 0/false/no/off=no)
export SLICK_PROMPT_GIT_FETCH_INTERVAL=60      # Minimum seconds between background fetches per repo (0=every prompt)
export SLICK_PROMPT_GIT_FETCH_TIMEOUT=5        # Seconds to wait for the background git fetch
export SLICK_PROMPT_JOBS=1                     # Show running and stopped Zsh jobs (0=off)
export SLICK_PROMPT_NO_GIT_UNAME=0             # Hide git username (1=hide, 0=show)
export SLICK_PROMPT_PLAIN=auto                 # Plain one-line prompt (auto=when an agent is detected, 1=always, 0=never)
export SLICK_PROMPT_NON_BREAKING_SPACE=$' ' # Non-breaking space character (default: U+00A0)
export SLICK_PROMPT_CURSOR_SHAPE=dynamic       # Block in command/visual mode, bar otherwise
export SLICK_PROMPT_TRANSIENT=1                # Compact previous prompt in scrollback (0=disable)
export SLICK_PROMPT_THEME=                     # classic = previous 256-color defaults and plain Unicode symbols
export SLICK_PROMPT_K8S_FULL_CONTEXT=0         # Show the Kubernetes context name unshortened (1)
export SLICK_PROMPT_SHORT_CONTEXT=0            # Shorten context markers like (󰸏 prod) -> (󰸏)
export SLICK_PROMPT_SHORT_PATH=0               # Compact path like ~/p/r/slick (1=short, 0=full %~)
export SLICK_PROMPT_SHORT_TIMESTAMP=0          # Show only time in transient prompt (1=HH:MM:SS, 0=ISO8601)
```

#### Prompt Symbols
```bash
export SLICK_PROMPT_SYMBOL="$"                 # Main prompt symbol
export SLICK_PROMPT_VICMD_SYMBOL=">"           # Vi command mode symbol
export SLICK_PROMPT_ROOT_SYMBOL="#"            # Root user symbol
export SLICK_PROMPT_GIT_REMOTE_AHEAD=$'\uf176'     # Git ahead symbol
export SLICK_PROMPT_GIT_REMOTE_BEHIND=$'\uf175'    # Git behind symbol
export SLICK_PROMPT_GIT_AUTH_SYMBOL=$'\uf456'      # Git auth failed symbol
export SLICK_PROMPT_GIT_OFFLINE_SYMBOL=$'\U000F0319'  # Git remote unreachable symbol
export SLICK_PROMPT_GIT_BRANCH_SYMBOL=$'\ue0a0'  # Default; set to "" to disable
export SLICK_PROMPT_TOOLBOX_SYMBOL=$'\U000F09AC'  # Toolbx marker symbol
export SLICK_PROMPT_DEVPOD_SYMBOL=$'\uf487'          # DevPod marker symbol
export SLICK_PROMPT_SSHPOD_SYMBOL=$'\U000F8000'      # SSHPod Icons hexagon
export SLICK_PROMPT_TIME_ELAPSED_SYMBOL=$'\uf520'    # Shown before the elapsed time ("" = none)
export SLICK_PROMPT_GIT_WORKTREE_SYMBOL=$'\uec7e'      # Prefix for the linked worktree count ("" hides it)
export SLICK_PROMPT_GIT_STASH_SYMBOL=$'\uf51e'       # Shown before the number of stashes ("" = no count)
export SLICK_PROMPT_JOBS_SYMBOL=$'\uf4a0'            # Job indicator glyph ("" = text only)
export SLICK_PROMPT_EXIT_CODE=1                      # Show a failed command's exit status before the symbol (0 = off)
export SLICK_PROMPT_AWS_SYMBOL=$'\U000F0E0F'   # AWS marker symbol ("" = text form)
export SLICK_PROMPT_K8S_SYMBOL=$'\U000F10FE'   # Kubernetes marker symbol ("" = text form)
export SLICK_PROMPT_ANSIBLE_SYMBOL=$'\U000F109A' # Ansible marker symbol ("" = text form)
export SLICK_PROMPT_PYTHON_ENV_SYMBOL=$'\U000F0320' # Virtualenv/pyenv symbol ("" = text form)
```

#### Colors
```bash
# Colors can be named (red, blue, etc.), numbers (0-255),
# or #RRGGBB hex values on truecolor terminals.
export SLICK_PROMPT_AGENT_COLOR='#A9B1D6'      # Coding-agent marker color
export SLICK_PROMPT_AWS_COLOR='#FF9900'        # AWS marker color
export SLICK_PROMPT_ERROR_COLOR='#FF6B6B'      # Error message color
export SLICK_PROMPT_DEVPOD_COLOR='#B4A7FF'     # DevPod marker color
export SLICK_PROMPT_SSHPOD_COLOR=gradient     # SSHPod marker colors
export SLICK_PROMPT_K8S_COLOR='#5B8DEF'        # Kubernetes marker color
export SLICK_PROMPT_ANSIBLE_COLOR='#FF5F5F'    # Ansible marker color
export SLICK_PROMPT_PATH_COLOR='#7DBFE8'       # Directory path color
export SLICK_PROMPT_JOBS_COLOR='#E990A9'       # Background job indicator color
export SLICK_PROMPT_PYTHON_ENV_COLOR='#FFD43B' # Virtualenv/pyenv color
export SLICK_PROMPT_SYMBOL_COLOR=5             # Prompt symbol color (the terminal's magenta)
export SLICK_PROMPT_VICMD_COLOR='#EED49F'      # Vi command mode color
export SLICK_PROMPT_ROOT_COLOR='#FF6B6B'       # Root user color
export SLICK_PROMPT_SSH_COLOR='#7C8597'        # SSH session color
export SLICK_PROMPT_TIME_ELAPSED_COLOR='#EED49F' # Command time color
export SLICK_PROMPT_TOOLBOX_COLOR='#F4DBD6'    # Toolbx marker color
```

#### Git Colors
```bash
export SLICK_PROMPT_GIT_BRANCH_COLOR='#F4BF75' # Branch name color
export SLICK_PROMPT_GIT_BRANCH_SYMBOL_COLOR='#A6DA95' # Git branch symbol color
export SLICK_PROMPT_GIT_MAIN_BRANCH_COLOR='#E5484D' # main/master branch color
export SLICK_PROMPT_GIT_ACTION_COLOR='#EED49F' # Git action (merge, rebase) color
export SLICK_PROMPT_GIT_STATUS_STYLE=signs      # Git details: signs (~1 +2 -3 ?4 staged | ⇣2) or letters ([M 1 A 2 D 3 ?? 4] ⇣2 [staged])
export SLICK_PROMPT_SEPARATOR_COLOR='#4A5263'   # The | between groups of details in the signs style
export SLICK_PROMPT_GIT_STATUS_COLORS='conflict=#FF6B6B,modified=#EED49F,added=#A6DA95,deleted=#FF6B6B,renamed=#7DBFE8,untracked=#7C8597'  # Color per kind in the signs style
export SLICK_PROMPT_GIT_STATUS_COLOR='#C6A0F6' # Letters style color, and any kind missing above
export SLICK_PROMPT_GIT_STAGED_COLOR='#CDD6F4' # Staged files color
export SLICK_PROMPT_GIT_WORKTREE_COLOR='#8BD5CA'  # Linked worktree count color
export SLICK_PROMPT_GIT_STASH_COLOR='#F5A97F'  # Stash count color
export SLICK_PROMPT_GIT_REMOTE_COLOR='#8BD5CA' # Remote status color
export SLICK_PROMPT_GIT_UNAME_COLOR='#7C8597'  # Git username color
export SLICK_PROMPT_GIT_AUTH_COLOR='#FF6B6B'   # Git auth failed color
export SLICK_PROMPT_GIT_OFFLINE_COLOR='#EED49F' # Git remote unreachable color
```

`SLICK_PROMPT_GIT_BRANCH_SYMBOL` is printed immediately before the branch name, for example ` main`. The default is ``. In `zsh`, you can set it safely with `export SLICK_PROMPT_GIT_BRANCH_SYMBOL=$'\ue0a0'`, or disable it with `export SLICK_PROMPT_GIT_BRANCH_SYMBOL=""`.

The branch symbol color comes from `SLICK_PROMPT_GIT_BRANCH_SYMBOL_COLOR`, which defaults to `#A6DA95` (green). The branch text uses `SLICK_PROMPT_GIT_MAIN_BRANCH_COLOR` for `main`/`master`, and `SLICK_PROMPT_GIT_BRANCH_COLOR` for other branches. `SLICK_PROMPT_GIT_MASTER_BRANCH_COLOR` is still supported as a deprecated fallback alias for compatibility.

`PIPENV_ACTIVE_COLOR` is still honored as a legacy fallback, but `SLICK_PROMPT_PYTHON_ENV_COLOR` is the preferred setting for Python environments.

#### Git status signs

Changes in the working tree are shown with the marks `git diff` uses, each kind in its own color and followed by its count:

| Sign | Meaning | `git status` letters it sums up |
|---|---|---|
| `×` | conflict | `UU` |
| `~` | modified | `M`, `MM`, `AM`, `T` |
| `+` | added | `A` |
| `-` | deleted | `D` |
| `»` | renamed | `R` |
| `?` | untracked | `??` |

So `~2 -1 ?3` means two modified files, one deleted and three untracked.

There are no brackets. A dim `|` (`SLICK_PROMPT_SEPARATOR_COLOR`) separates up to three groups: the local tree (the changes, a rebase or merge in progress, `staged`, stash and linked worktree counts), the remote (the ahead/behind arrows and a fetch problem), and the elapsed time, which is not about git. For example `~2 ?3 staged 2 | ⇣1 | 1m15s`. A separator only appears between two groups that are both shown, so a repository with one modified file shows just `~1`.

`SLICK_PROMPT_GIT_STATUS_STYLE=letters` brings back the previous form, `[M 2 D 1 ?? 3] ⇣1 [staged]`, which plain mode always uses and the classic theme uses by default. `SLICK_PROMPT_GIT_STATUS_COLORS` sets the color of each kind as a `name=color` list (`conflict`, `modified`, `added`, `deleted`, `renamed`, `untracked`).

A repository with one linked worktree shows `1` (`wt:1` in plain mode) in both the main checkout and the linked checkout. The count excludes the main checkout. Run `git worktree list` to see the paths and branches. The classic theme hides the count by default. Set `SLICK_PROMPT_GIT_WORKTREE_SYMBOL="wt:"` for a text label in any theme.

A detached checkout shows ` detached @ a31c42f`. Switching to a branch such as `review-fix` changes the label to ` review-fix`. Both use the configured `SLICK_PROMPT_GIT_BRANCH_SYMBOL`.

#### Default look: Nerd Font and truecolor

Out of the box slick uses [Nerd Font](https://www.nerdfonts.com/) glyphs and a pastel truecolor (`#RRGGBB`) palette tuned for dark backgrounds.

Default prompt icons and their colors:

| Marker | Default symbol | Default color |
|---|---|---|
| DevPod | `oct-package` (U+F487) | `#B4A7FF` |
| SSHPod | [SSHPod Icons hexagon](#sshpod-icons-font) (U+F8000) | `#818CF8` → `#2DD4BF` |
| Kubernetes | `md-kubernetes` (U+F10FE) | `#5B8DEF` |
| AWS | `md-aws` (U+F0E0F) | `#FF9900` |
| OpenBao / Vault | `md-shield-outline` (U+F0499) | `#7EE6C3` |
| Python | `md-language_python` (U+F0320) | `#FFD43B` |
| Ansible | `md-ansible` (U+F109A) | `#FF5F5F` |
| Toolbx | `md-toolbox` (U+F09AC) | `#F4DBD6` |
| Git branch | `pl-branch` (U+E0A0) | `#A6DA95` |
| Git linked worktrees | `cod-worktree` (U+EC7E, Nerd Fonts 3.5+) | `#8BD5CA` |
| Git auth failed | `oct-lock` (U+F456) | `#FF6B6B` |
| Git remote unreachable | `md-lan-disconnect` (U+F0319) | `#EED49F` |
| Git ahead / behind | `fa-long_arrow_up` (U+F176) / `fa-long_arrow_down` (U+F175) | `#8BD5CA` |
| Elapsed time | `oct-stopwatch` (U+F520) | `#EED49F` |

AWS and Python use their brand colors; DevPod purple, Kubernetes blue and Ansible red are lightened versions of theirs. The remaining default colors are listed under [Colors](#colors) and [Git Colors](#git-colors).

These defaults assume three things about your terminal:

- **A Nerd Font.** Most icons need Nerd Fonts v3 or newer. The default SSHPod hexagon uses its own font.
- **Truecolor (24-bit) support.** Ghostty, Alacritty, kitty, foot, WezTerm and iTerm2 have it. On a terminal without it, zsh may show the wrong color or none.
- **A dark background.** Hex colors are fixed and do not follow your terminal theme, so the pale defaults are hard to read on a light theme.

If any of these does not hold, switch every default back at once with the classic theme:

```bash
export SLICK_PROMPT_THEME=classic
```

The classic theme restores the defaults used before 0.28.0: 256-color codes that follow your terminal theme, and plain Unicode symbols (`☁`, `⎈`, `🐍`, `🅰`, `▣`, `🔒`, `⚠`, `⇡`, `⇣`), and shows no symbol before the elapsed time. The DevPod and git branch symbols were Nerd Font glyphs then too and stay that way; set `SLICK_PROMPT_DEVPOD_SYMBOL` and `SLICK_PROMPT_GIT_BRANCH_SYMBOL` yourself if you have no Nerd Font. Any `SLICK_PROMPT_*` variable you set still wins over the theme.

To change only some defaults, set those variables in your `.zshrc`. Every symbol and color is a plain environment variable, and colors accept names, `0`-`255` codes or hex. The block below is a starting point that needs neither a Nerd Font nor truecolor. It is not identical to the classic theme: the context markers get the nearest 256-color brand colors where classic uses `7` for all of them, DevPod gets an emoji and the git branch symbol is turned off. Copy the parts you need:

```bash
# No Nerd Font: plain Unicode symbols ("" gives the text form, such as (k8s dev-cluster))
export SLICK_PROMPT_K8S_SYMBOL="⎈"
export SLICK_PROMPT_AWS_SYMBOL="☁"
export SLICK_PROMPT_PYTHON_ENV_SYMBOL="🐍"
export SLICK_PROMPT_ANSIBLE_SYMBOL="🅰"
export SLICK_PROMPT_DEVPOD_SYMBOL="📦"
export SLICK_PROMPT_SSHPOD_SYMBOL=""
export SLICK_PROMPT_TOOLBOX_SYMBOL="▣"
export SLICK_PROMPT_GIT_BRANCH_SYMBOL=""
export SLICK_PROMPT_GIT_AUTH_SYMBOL="🔒"
export SLICK_PROMPT_GIT_OFFLINE_SYMBOL="⚠"
export SLICK_PROMPT_GIT_REMOTE_AHEAD="⇡"
export SLICK_PROMPT_GIT_REMOTE_BEHIND="⇣"
export SLICK_PROMPT_TIME_ELAPSED_SYMBOL=""
export SLICK_PROMPT_GIT_WORKTREE_SYMBOL="wt:"
export SLICK_PROMPT_GIT_STASH_SYMBOL=""   # the classic theme shows no stash count
export SLICK_PROMPT_EXIT_CODE=0          # nor the exit status

# No truecolor or a light theme: 256-color codes
export SLICK_PROMPT_AGENT_COLOR=7
export SLICK_PROMPT_AWS_COLOR=208
export SLICK_PROMPT_K8S_COLOR=33
export SLICK_PROMPT_PYTHON_ENV_COLOR=220
export SLICK_PROMPT_ANSIBLE_COLOR=160
export SLICK_PROMPT_DEVPOD_COLOR=147
export SLICK_PROMPT_SSHPOD_COLOR=44
export SLICK_PROMPT_TOOLBOX_COLOR=3
export SLICK_PROMPT_PATH_COLOR=74
export SLICK_PROMPT_SYMBOL_COLOR=5
export SLICK_PROMPT_VICMD_COLOR=3
export SLICK_PROMPT_ROOT_COLOR=1
export SLICK_PROMPT_SSH_COLOR=8
export SLICK_PROMPT_ERROR_COLOR=196
export SLICK_PROMPT_TIME_ELAPSED_COLOR=3
export SLICK_PROMPT_GIT_BRANCH_COLOR=3
export SLICK_PROMPT_GIT_BRANCH_SYMBOL_COLOR=2
export SLICK_PROMPT_GIT_MAIN_BRANCH_COLOR=160
export SLICK_PROMPT_GIT_ACTION_COLOR=3
export SLICK_PROMPT_GIT_STATUS_COLOR=5
export SLICK_PROMPT_GIT_STATUS_STYLE=letters   # the classic theme shows [M 1 ?? 2]
export SLICK_PROMPT_GIT_STAGED_COLOR=7
export SLICK_PROMPT_GIT_REMOTE_COLOR=6
export SLICK_PROMPT_GIT_UNAME_COLOR=8
export SLICK_PROMPT_GIT_AUTH_COLOR=red
export SLICK_PROMPT_GIT_OFFLINE_COLOR=3
```

The timestamp of the transient prompt has no setting of its own: it is `#7C8597`, or `8` with the classic theme.

### Example Configurations

#### Minimal/Fast (no network calls)
```bash
export SLICK_PROMPT_GIT_FETCH=0           # No git fetch
export SLICK_PROMPT_NO_GIT_UNAME=1        # Hide username
export SLICK_PROMPT_SYMBOL=">"            # Simple symbol
```

#### Colorful
```bash
export SLICK_PROMPT_SYMBOL="➜"
export SLICK_PROMPT_SYMBOL_COLOR=cyan
export SLICK_PROMPT_PATH_COLOR=blue
export SLICK_PROMPT_GIT_BRANCH_COLOR=yellow
export SLICK_PROMPT_ERROR_COLOR=red
```

#### Nerd Fonts (Monoid, JetBrainsMono, etc.)
⚠️ **Requires a Nerd Font** - Works great with Monoid Nerd Font, JetBrainsMono Nerd Font, FiraCode Nerd Font

```bash
# Example with Monoid Nerd Font or similar Nerd Fonts
export SLICK_PROMPT_SYMBOL=""           # nf-oct-chevron_right
export SLICK_PROMPT_VICMD_SYMBOL=""       # nf-oct-chevron_left
export SLICK_PROMPT_ROOT_SYMBOL=""        # nf-fa-flash
export SLICK_PROMPT_GIT_AUTH_SYMBOL=""    # nf-fa-lock
export SLICK_PROMPT_GIT_REMOTE_AHEAD=""   # nf-md-arrow_up
export SLICK_PROMPT_GIT_REMOTE_BEHIND=""  # nf-md-arrow_down
```

**Download Nerd Fonts:** https://www.nerdfonts.com/

These symbols work with any Nerd Font (Monoid, JetBrainsMono, FiraCode, Hack, etc.)

See more examples in [envrc](envrc).

## Prompt Preview

Use the preview helper to render the prompt with simulated Toolbx, DevPod, SSHPod, AWS, Kubernetes, Ansible, Python and coding-agent contexts while keeping your current `SLICK_PROMPT_*` settings. It also shows the main branch, staged changes during a rebase, every kind of working tree change, a stash count, linked worktrees, a failed command with its exit status, vi command mode, a slow command, the git remote markers, the short context form, the classic theme and plain mode, and ends with a list of every symbol in its color:

```bash
just preview
just preview offline   # Show the Git remote unreachable marker on its own
just preview worktree  # Show the prompt with two linked worktrees
just preview fonts     # Compare the SSHPod glyphs
just preview jobs      # Show simulated running and stopped jobs
just preview-watch
```

Set `SLICK_PREVIEW_SSHPOD_HEXAGON_SYMBOL` to a character from your terminal font to add an SSHPod example after the symbol list. The [SSHPod Icons font](#sshpod-icons-font) provides the default hexagon at U+F8000.

The live prompt shows jobs tracked by the current Zsh session, for example `[ jobs:2 running:1 stopped:1]`. The marker appears only when there is a running or stopped job. Set `SLICK_PROMPT_JOBS=0` to turn it off.

Optional overrides let you tune the sample names and branch data, including dedicated AWS profile/region and multi-kubeconfig previews:

```bash
SLICK_PREVIEW_BRANCH=main \
SLICK_PREVIEW_STATUS="M 2" \
SLICK_PREVIEW_TOOLBOX_NAME=toolbox \
SLICK_PREVIEW_DEVPOD_NAME=workspace \
SLICK_PREVIEW_SSHPOD_NAME=demo \
SLICK_PREVIEW_AWS_PROFILE=prod \
SLICK_PREVIEW_AWS_REGION=eu-west-1 \
SLICK_PREVIEW_KUBECONFIG_PRIMARY=/tmp/dev-cluster \
SLICK_PREVIEW_KUBECONFIG_SECONDARY=/tmp/prod-cluster \
SLICK_PREVIEW_K8S_CONTEXT=dev-01-api.example.ts.net \
SLICK_PREVIEW_PYTHON_ENV=.venv \
SLICK_PREVIEW_ANSIBLE_INVENTORY=/tmp/hosts-prod.yml \
SLICK_PREVIEW_AGENT=claude \
just preview
```

The helper lives at `scripts/preview_prompt.zsh` and uses `print -P` so the prompt colors render as they would in `zsh`. It now shows dedicated AWS profile/region examples and both single-file and multi-file Kubernetes previews.

Additional control variables for the preview script:

| Variable | Default | Description |
|---|---|---|
| `SLICK_PREVIEW_BIN` | auto-detected | Path to the `slick` binary to use |
| `SLICK_PREVIEW_ELAPSED` | `0` | Simulated command elapsed time (seconds) |
| `SLICK_PREVIEW_INTERVAL` | `1` | Refresh interval in seconds for `preview-watch` |

## Transient Prompt

By default, slick rewrites the prompt you just used into a compact single-line form when you press Enter. The live prompt stays rich while you type; only the scrollback version is compacted. The transient form includes an RFC 3339 timestamp plus the key context markers, path, branch, and prompt symbol while omitting noisier git status details.

Use a shorter timestamp if you prefer:

```bash
export SLICK_PROMPT_SHORT_TIMESTAMP=1
```

Examples:

```text
2026-05-09T21:47:04+02:00 ~/p/r/slick  sandbox $
21:47:04 ~/p/r/slick  sandbox $
```

Disable it if you prefer the old behavior:

```bash
export SLICK_PROMPT_TRANSIENT=0
```

## Toolbx Detection

Slick detects when it is running inside Fedora Toolbx and shows the toolbox name before the path.

**Example:**
```bash
(󰦬 codex) ~/projects/slick main
❯
```

Configure the Toolbx marker:
```bash
export SLICK_PROMPT_TOOLBOX_SYMBOL=$'\U000F09AC'   # Default
export SLICK_PROMPT_TOOLBOX_COLOR='#F4DBD6'    # Default
```

## DevPod Detection

Slick detects when `DEVPOD` is set and shows `DEVPOD_WORKSPACE_ID` before the path.

**Example:**
```bash
(<devpod-symbol> hfile) ~/projects/slick main
❯
```

If the default DevPod symbol does not render correctly in your README viewer, that is expected: `` is a Nerd Font private-use glyph. In `zsh`, set it safely with `export SLICK_PROMPT_DEVPOD_SYMBOL=$'\uf487'`, or disable it with `export SLICK_PROMPT_DEVPOD_SYMBOL=""`. 

Configure the DevPod marker:
```bash
export SLICK_PROMPT_DEVPOD_SYMBOL=$'\uf487'      # Default
export SLICK_PROMPT_DEVPOD_COLOR='#B4A7FF' # Default
```

## SSHPod Detection

When `SSHPOD` is nonempty, Slick shows the SSHPod hexagon and the name from `SSHPOD_WORKSPACE_ID` before the path. The default theme colors the marker from indigo to teal and uses solid teal for the icon-only form. If both `DEVPOD` and `SSHPOD` are active, Slick shows both markers.

Slick omits the SSH `user@host` prefix when an SSHPod or DevPod marker is shown or when OpenSSH reports an `UNKNOWN` peer in `SSH_CONNECTION`. Root sessions still show the username.

```text
(󸀀 demo) ~/projects/slick main
❯
```

Install the [SSHPod Icons font](#sshpod-icons-font) to display the hexagon. To use the Nerd Font Octicons terminal glyph `` instead, add this to your `.zshrc`.

```zsh
export SLICK_PROMPT_SSHPOD_SYMBOL=$'\uf489'
```

Plain mode and the classic theme use `(sshpod demo)` by default. Set `SLICK_PROMPT_SSHPOD_SYMBOL=""` to use the text form in the default theme too.

Set `SLICK_PROMPT_SSHPOD_COLOR='#2DD4BF'` to use solid teal for the whole marker.

### SSHPod Icons font

[SSHPodIcons.ttf](fonts/SSHPodIcons.ttf) contains a single glyph based on the SSHPod logo. To install it for your user on Linux, run these commands from the Slick checkout.

```sh
install -Dm644 fonts/SSHPodIcons.ttf ~/.local/share/fonts/SSHPodIcons.ttf
fc-cache -f ~/.local/share/fonts
```

Add this line to your Ghostty config, typically `~/.config/ghostty/config` or `~/.config/ghostty/config.ghostty`, alongside your existing font settings.

```ini
font-codepoint-map = U+F8000=SSHPod Icons
```

Reload Ghostty’s config and open a new tab. The first command below should report the **SSHPod Icons** font, and the second compares Octicons with the hexagon.

```sh
ghostty +show-face --cp=0xF8000
just preview fonts
```

The [glyph source](fonts/sshpod-hexagon.svg) is adapted from the [SSHPod logo](https://github.com/sshpod/sshpod/blob/sandbox/docs/logo.svg), copyright © 2026 SSHPod, under the [BSD 3-Clause license](LICENSE). Rebuild with `python3 fonts/build.py` in an environment with FontTools installed.

## AWS Detection

Slick detects AWS context from environment variables. It prefers `AWS_PROFILE`, then `AWS_REGION`, then `AWS_DEFAULT_REGION`, and falls back to `(󰸏)` when only credential variables are present. The marker is rendered before the path.

**Examples:**
```bash
(󰸏 prod) ~/projects/slick main
❯

(󰸏 eu-central-1) ~/projects/slick main
❯
```

Configure the AWS marker:
```bash
export SLICK_PROMPT_AWS_SYMBOL=$'\U000F0E0F'        # Default; "" gives the text form (aws prod)
export SLICK_PROMPT_AWS_COLOR='#FF9900'   # Default
```

## OpenBao Target

A nonempty `BAO_ADDR` or, as a fallback, `VAULT_ADDR` displays the configured HTTP(S) endpoint as `(󰒙 vault.prod.example:8200)`. Slick keeps the full hostname and explicit port, omits credentials and other URL components, and never contacts the server. Short context or an unsupported address shows just `(󰒙)`. Plain mode and the classic theme use the text label `bao` by default.

```zsh
export SLICK_PROMPT_BAO_COLOR='#7EE6C3'
export SLICK_PROMPT_BAO_SYMBOL="󰒙"    # Outline shield (U+F0499). Set to "" for the text label.
```

## Kubernetes Detection

Slick shows a Kubernetes marker when `KUBECONFIG` is set. Nothing is shown when it is unset, even if `~/.kube/config` exists.

With `SLICK_PROMPT_SHORT_CONTEXT=1`, a nonempty `KUBECONFIG` displays the compact marker without opening any of the listed files.

The marker shows the current context, the one `kubectl config current-context` prints: the `current-context` of the first file listed in `KUBECONFIG` that sets one. Slick reads that line from the file itself and never runs `kubectl`, so the prompt stays fast. Long names are shortened: a name is cut at its first dot, and an EKS ARN shows only its cluster name.

| Current context | Shown as |
|---|---|
| `dev` | `(󱃾 dev)` |
| `uk-dev-01-api.example.ts.net` | `(󱃾 uk-dev-01-api)` |
| `arn:aws:eks:eu-central-1:123456789012:cluster/prod` | `(󱃾 prod)` |

Slick is not a YAML parser: to keep the prompt fast it reads only what it can read with certainty, and otherwise shows the file name instead of a context.

- **Read:** a kubeconfig as `kubectl` writes it, that is YAML with its keys at the start of the line and `current-context: name` on one line (plain, or in quotes without escapes), and JSON.
- **File name shown instead:** any other YAML form (an indented or flow-style top level, anchors, tags, escapes, a value on the next line, a quoted value or flow collection that spans lines anywhere in the file, several documents), a name YAML reads as a number, date or boolean, a file over 1 MiB, not in UTF-8 or with control characters, and an entry that is not a readable regular file. The search stops at such an entry, so the context of a later file is never shown in its place.
- **Differences from `kubectl`:** slick reads one key and does not validate the rest of the kubeconfig, and it stops at the first file that sets a context without opening the files after it. A file that `kubectl` rejects for another reason (a wrong `kind`, a malformed cluster entry, a broken later file) can therefore still show its context.

At most 32 `KUBECONFIG` entries are read. The name is shown without control, bidirectional-formatting and private-use characters, up to 64 characters.

If no context can be determined, Slick shows the basename of the first nonempty entry. If opening that entry reported a missing file, Slick adds `missing`. For a generic filename such as `config` or `kubeconfig`, it includes the immediate parent when available, for example `(󱃾 wurzellos-fi-prod-01/kubeconfig missing)`. A missing entry is skipped if a later file supplies the current context. An existing empty or unreadable file keeps the ordinary filename fallback.

Configure the Kubernetes marker:
```bash
export SLICK_PROMPT_K8S_SYMBOL=$'\U000F10FE'        # Default; "" gives the text form (k8s dev-cluster)
export SLICK_PROMPT_K8S_COLOR='#5B8DEF'   # Default
export SLICK_PROMPT_K8S_FULL_CONTEXT=0    # Default; 1 shows the name unshortened (up to 64 characters)
```

## Python Environment Detection

Slick shows the active Python environment as `(󰌠 project)`. It reads the environment only, in this order: `VIRTUAL_ENV_PROMPT`, the directory name of `VIRTUAL_ENV`, then `PYENV_VERSION`. A project with a `.venv` directory shows nothing until the environment is activated.

Configure the Python marker:
```bash
export SLICK_PROMPT_PYTHON_ENV_SYMBOL=$'\U000F0320'   # Default; "" gives the text form (project)
export SLICK_PROMPT_PYTHON_ENV_COLOR='#FFD43B' # Default
```

## Ansible Detection

Slick shows `(󱂚)` when any `ANSIBLE_*` environment variable has a nonempty value. For example, `ANSIBLE_REMOTE_USER=deploy` enables the marker in any directory. If `ANSIBLE_INVENTORY` names an inventory, Slick adds the basename of its first entry, as in `(󱂚 hosts-prod.yml)`.

When those variables are empty or unset, Slick checks only whether `./ansible.cfg` is a regular file. This shows the marker in the directory containing the config. To keep it visible in subdirectories as well, export `ANSIBLE_CONFIG` with the full config path in your project environment.

Configure the Ansible marker:
```bash
export SLICK_PROMPT_ANSIBLE_SYMBOL=$'\U000F109A'    # Default; "" gives the text form (ansible)
export SLICK_PROMPT_ANSIBLE_COLOR='#FF5F5F' # Default
```

## Coding Agent Detection

Slick shows a marker when a coding agent started the shell, so you can tell at a glance that a pane belongs to an agent: `(🤖 claude)`, `(🤖 codex)`.

The agent is detected from, in order:

1. `SLICK_PROMPT_AGENT`: an explicit name. `0`, `false`, `no` or `off` hides the marker and switches detection off.
2. `CODEX_SESSION_ID` or `CODEX_THREAD_ID`: Codex.
3. `CLAUDECODE`: Claude Code.
4. `AI_AGENT`: any other tool; the name is the part before the first `_` (`gemini_1-0_agent` renders as `gemini`).

The order is fixed. Agents inherit each other's environment, so a nested session carries several of these at once: Codex started from Claude Code shows `codex`, but Claude Code started from Codex also shows `codex`. Set `SLICK_PROMPT_AGENT` to name the inner tool in that case.

```bash
export SLICK_PROMPT_AGENT_SYMBOL=🤖                   # Default symbol
export SLICK_PROMPT_AGENT_SYMBOLS="claude=✳,codex=◎"  # Optional per-agent symbols
export SLICK_PROMPT_AGENT_COLOR='#A9B1D6'      # Default
```

With `SLICK_PROMPT_SHORT_CONTEXT=1` the marker shrinks to `(🤖)`.

A terminal multiplexer may start an agent's panes itself, in which case the agent's variables are not inherited. Set the name when opening the pane, for example `herdr pane split --env SLICK_PROMPT_AGENT=claude`.

## Plain Prompt

Programs that read the terminal (coding agents, scripts matching on the prompt) are better served by a prompt without colours, cursor escape codes, a second line or a non-breaking space. Plain mode renders the same information on one line and ends with an ordinary space:

```
(🤖 claude) nbari ~/projects/slick main [M 1] ⇣2 $ 
```

```bash
export SLICK_PROMPT_PLAIN=auto   # Default: plain when a coding agent is detected
export SLICK_PROMPT_PLAIN=1      # Always plain
export SLICK_PROMPT_PLAIN=0      # Never plain
```

Symbols made of icon-font glyphs (Nerd Font private-use characters, which is what most defaults are) are replaced by words in plain mode, because a program cannot tell what such a glyph depicts. Symbols you set to ordinary characters or emoji are kept.

| Element | Plain mode with an icon-font symbol |
|---|---|
| AWS, Kubernetes, Ansible, Python | the text form: `(aws prod)`, `(k8s dev-cluster)`, `(ansible)`, `(project)` |
| Toolbx, DevPod, SSHPod | `(toolbox codex)`, `(devpod hfile)`, `(sshpod demo)` |
| Coding agent (the default `🤖` is an emoji and is kept) | `(claude)` |
| Git branch symbol | omitted |
| Git auth failed / remote unreachable | `auth-failed` / `offline` |
| Git stash count | `stash:2` |
| Git linked worktrees | `wt:2` |
| Git status signs (`~1 ?2`) | the letters form: `[M 1 ?? 2]` |
| Ahead / behind arrows | the built-in `⇡` / `⇣` |
| Prompt symbol, root symbol, vi command mode symbol | `$`, `#`, `>` |
| Elapsed-time symbol | omitted |

The transient prompt is not used in plain mode, so the line is not rewritten when a command runs.

## Background Fetch

To show how far the branch is ahead of or behind its remote, Slick runs `git fetch` in the background. It does so at most once every 60 seconds per repository, so the first prompt in a repository fetches and the following ones only read local state. Entering another repository fetches right away, because each repository is timed separately.

```bash
export SLICK_PROMPT_GIT_FETCH_INTERVAL=60   # Default, in seconds; 0 fetches on every prompt
export SLICK_PROMPT_GIT_FETCH_TIMEOUT=5     # Default, in seconds
export SLICK_PROMPT_GIT_FETCH=0             # Never fetch
```

## 🔒 Remote Status Detection

Slick automatically detects problems talking to the git remote and shows a marker:

| Marker | Meaning |
| --- | --- |
|  `SLICK_PROMPT_GIT_AUTH_SYMBOL` | The remote rejected your credentials (SSH key/token). |
| 󰌙 `SLICK_PROMPT_GIT_OFFLINE_SYMBOL` | The remote could not be reached at all (no network, DNS failure, host down). |

Only one marker is shown at a time; an authentication failure takes precedence.

**How it works (Streaming Async Prompts):**
- **Instant display**: Prompt shows immediately with the cached remote status (from previous runs)
- **Async update**: If git fetch is enabled, the check runs in the background after the prompt is drawn
- **Cache-based**: Remote status is cached for 5 minutes in `~/.cache/slick/`
- **Non-blocking**: Uses tokio for true async I/O - no delays, no hanging
- **Smart timeout**: Git fetch gives up after `SLICK_PROMPT_GIT_FETCH_TIMEOUT` seconds (default 5)

**Three-phase rendering:**
1. **Phase 1 (0ms)**: Display prompt immediately with all local git info + cached remote status
2. **Phase 2 (async)**: Git status updates (~10-50ms), then `git fetch` runs in the background
3. **Phase 3 (async)**: Once the fetch settles, the ahead/behind counts and the remote
   status marker are recomputed and the prompt is redrawn — but only if something actually changed

Phase 3 is what makes the ahead/behind arrows reflect commits that landed on the remote since your last fetch, so
`cd`-ing into a repository shows whether you need to pull or push without waiting for a second prompt.

Configure the markers:
```bash
export SLICK_PROMPT_GIT_AUTH_SYMBOL=$'\uf456'         # Default
export SLICK_PROMPT_GIT_AUTH_COLOR='#FF6B6B'   # Default
export SLICK_PROMPT_GIT_OFFLINE_SYMBOL=$'\U000F0319'  # Default
export SLICK_PROMPT_GIT_OFFLINE_COLOR='#EED49F' # Default
```

See [TEST_README.md](TEST_README.md#test-auth-lock-detection) for testing instructions.

## Releasing

Releases are prepared on `sandbox`, qualified on `develop`, and published with `just release`. See [RELEASING.md](RELEASING.md).

___
Inspired by:

* [pure](https://github.com/sindresorhus/pure)
* [purs](https://github.com/xcambar/purs)
* [zsh-efgit-prompt](https://github.com/ericfreese/zsh-efgit-prompt)
