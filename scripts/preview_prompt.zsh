#!/usr/bin/env zsh

set -euo pipefail
setopt extended_glob

ROOT_DIR=${0:A:h:h}
SLICK_BIN=${SLICK_PREVIEW_BIN:-${CARGO_TARGET_DIR:-$ROOT_DIR/target}/debug/slick}
SLICK_PREVIEW_BRANCH=${SLICK_PREVIEW_BRANCH:-develop}
SLICK_PREVIEW_STATUS=${SLICK_PREVIEW_STATUS:-M 10}
SLICK_PREVIEW_ELAPSED=${SLICK_PREVIEW_ELAPSED:-0}
SLICK_PREVIEW_INTERVAL=${SLICK_PREVIEW_INTERVAL:-1}
SLICK_PREVIEW_TOOLBOX_NAME=${SLICK_PREVIEW_TOOLBOX_NAME:-codex}
SLICK_PREVIEW_DEVPOD_NAME=${SLICK_PREVIEW_DEVPOD_NAME:-hfile}
SLICK_PREVIEW_SSHPOD_NAME=${SLICK_PREVIEW_SSHPOD_NAME:-demo}
SLICK_PREVIEW_AWS_PROFILE=${SLICK_PREVIEW_AWS_PROFILE:-${SLICK_PREVIEW_AWS_LABEL:-prod}}
SLICK_PREVIEW_AWS_REGION=${SLICK_PREVIEW_AWS_REGION:-eu-central-1}
SLICK_PREVIEW_KUBECONFIG_PRIMARY=${SLICK_PREVIEW_KUBECONFIG_PRIMARY:-${SLICK_PREVIEW_KUBECONFIG:-/tmp/dev-cluster}}
SLICK_PREVIEW_KUBECONFIG_SECONDARY=${SLICK_PREVIEW_KUBECONFIG_SECONDARY:-/tmp/prod-cluster}
SLICK_PREVIEW_K8S_CONTEXT=${SLICK_PREVIEW_K8S_CONTEXT:-dev-01-api.example.ts.net}
SLICK_PREVIEW_PYTHON_ENV=${SLICK_PREVIEW_PYTHON_ENV:-venv}
SLICK_PREVIEW_ANSIBLE_INVENTORY=${SLICK_PREVIEW_ANSIBLE_INVENTORY:-/tmp/hosts-prod.yml}
SLICK_PREVIEW_AGENT=${SLICK_PREVIEW_AGENT:-claude}

# json_string <text>: a JSON string literal for <text>.
json_string() {
  local text=$1 out='' char
  local -i i code
  for (( i = 1; i <= ${#text}; i++ )); do
    char=$text[i]
    code=$(( #char ))
    if [[ $char == '"' || $char == '\' ]]; then
      out+="\\$char"
    elif (( code < 32 )); then
      out+=$(printf '\\u%04x' "$code")
    else
      out+=$char
    fi
  done
  printf '"%s"' "$out"
}

# prompt_data <auth_failed> <fetch_failed> [remote marker...]
prompt_data() {
  local auth_failed=$1 fetch_failed=$2
  shift 2
  local marker
  local -a markers
  for marker in "$@"; do
    markers+=("$(json_string "$marker")")
  done
  printf '{"action":%s,"auth_failed":%s,"fetch_failed":%s,"branch":%s,"detached_commit":%s,"remote":[%s],"staged":%s,"status":%s,"stash":%s,"linked_worktrees":%s,"u_name":""}' \
    "$(json_string "${PREVIEW_ACTION:-}")" "$auth_failed" "$fetch_failed" \
    "$(json_string "${PREVIEW_BRANCH:-$SLICK_PREVIEW_BRANCH}")" "$(json_string "${PREVIEW_DETACHED_COMMIT:-}")" "${(j:,:)markers}" \
    "${PREVIEW_STAGED:-false}" "$(json_string "${PREVIEW_STATUS:-$SLICK_PREVIEW_STATUS}")" \
    "$(( ${PREVIEW_STASH:-0} ))" "$(( ${PREVIEW_WORKTREES:-0} ))"
}

# Whether the classic theme is selected, read as the binary reads it
# (surrounding whitespace and letter case do not matter).
is_classic_theme() {
  local theme=${SLICK_PROMPT_THEME:-}
  theme=${${theme##[[:space:]]#}%%[[:space:]]#}
  [[ $theme == (#i)classic ]]
}

typeset -A PREVIEW_DEFAULTS

load_preview_defaults() {
  local help_text line
  local pattern='^[[:space:]]*(SLICK_PROMPT_[A-Z0-9_]+)="?([^"[:space:]]*)'
  help_text=$("$SLICK_BIN" prompt --help)
  for line in "${(@f)help_text}"; do
    if [[ $line =~ $pattern ]]; then
      PREVIEW_DEFAULTS[$match[1]]=$match[2]
    fi
  done
}

# setting <NAME>: the value slick uses for SLICK_PROMPT_<NAME>: the caller's
# when it is set (even to nothing), otherwise the built-in default.
setting() {
  local name=SLICK_PROMPT_$1
  if (( ${(P)+name} )); then
    print -rn -- "${(P)name}"
  elif is_classic_theme && [[ -n ${CLASSIC[$1]+set} ]]; then
    print -rn -- "$CLASSIC[$1]"
  else
    print -rn -- "${PREVIEW_DEFAULTS[$name]-}"
  fi
}

# Classic-theme values of the settings this script reads.
typeset -A CLASSIC=(
  GIT_REMOTE_AHEAD '⇡' GIT_REMOTE_BEHIND '⇣'
)

PROMPT_DATA=''
AHEAD=''
BEHIND=''

init_data() {
  PROMPT_DATA=$(prompt_data false false)
  AHEAD="$(setting GIT_REMOTE_AHEAD)1"
  BEHIND="$(setting GIT_REMOTE_BEHIND)2"
}

TOOLBOX_TMP=''

cleanup() {
  if [[ -n ${TOOLBOX_TMP} && -d ${TOOLBOX_TMP} ]]; then
    rm -rf -- "$TOOLBOX_TMP"
  fi
}
trap cleanup EXIT

usage() {
  cat <<'USAGE'
Usage: zsh scripts/preview_prompt.zsh [offline | worktree | fonts | jobs | --watch]

Use offline to preview the Git remote unreachable marker on its own.
Use worktree to preview the linked worktree count.
Use fonts to compare the Octicons and SSHPod Icons workspace markers.
Use jobs to preview the background job indicator with simulated jobs.

Renders prompt previews for the common context markers using the current
SLICK_PROMPT_* environment variables plus simulated Toolbx, DevPod, SSHPod, AWS, k8s,
Ansible, Python and coding-agent contexts, the git remote status markers and
the classic theme.

The coloured prompt is shown even when an agent runs the preview; set
SLICK_PROMPT_PLAIN to change that.

Optional environment overrides:
  SLICK_PREVIEW_BRANCH=main
  SLICK_PREVIEW_STATUS="M 2"
  SLICK_PREVIEW_TOOLBOX_NAME=toolbox
  SLICK_PREVIEW_DEVPOD_NAME=workspace
  SLICK_PREVIEW_SSHPOD_NAME=demo
  SLICK_PREVIEW_SSHPOD_HEXAGON_SYMBOL=<glyph from your terminal font>
  SLICK_PREVIEW_AWS_PROFILE=prod
  SLICK_PREVIEW_AWS_REGION=eu-west-1
  SLICK_PREVIEW_KUBECONFIG_PRIMARY=/tmp/dev-cluster
  SLICK_PREVIEW_KUBECONFIG_SECONDARY=/tmp/prod-cluster
  SLICK_PREVIEW_K8S_CONTEXT=dev-01-api.example.ts.net
  SLICK_PREVIEW_PYTHON_ENV=.venv
  SLICK_PREVIEW_ANSIBLE_INVENTORY=/tmp/hosts-prod.yml
  SLICK_PREVIEW_AGENT=claude
  SLICK_PREVIEW_INTERVAL=2

Compatibility aliases still supported:
  SLICK_PREVIEW_AWS_LABEL
  SLICK_PREVIEW_KUBECONFIG
USAGE
}

ensure_binary() {
  if [[ -n ${SLICK_PREVIEW_BIN:-} ]]; then
    return
  fi

  cargo build --quiet --bin slick --target-dir "${CARGO_TARGET_DIR:-$ROOT_DIR/target}" --manifest-path "$ROOT_DIR/Cargo.toml"
}

setup_toolbox_fixture() {
  TOOLBOX_TMP=$(mktemp -d)
  : > "$TOOLBOX_TMP/.toolboxenv"
  printf 'engine="podman"\nname="%s"\nid="preview"\n' "$SLICK_PREVIEW_TOOLBOX_NAME" > "$TOOLBOX_TMP/.containerenv"
  printf 'apiVersion: v1\ncurrent-context: %s\nkind: Config\n' "$SLICK_PREVIEW_K8S_CONTEXT" > "$TOOLBOX_TMP/kubeconfig"
}

preview_kubeconfig() {
  if [[ -n $SLICK_PREVIEW_KUBECONFIG_SECONDARY ]]; then
    printf '%s:%s' "$SLICK_PREVIEW_KUBECONFIG_PRIMARY" "$SLICK_PREVIEW_KUBECONFIG_SECONDARY"
  else
    printf '%s' "$SLICK_PREVIEW_KUBECONFIG_PRIMARY"
  fi
}

render_prompt() {
  local -a env_args
  local name
  env_args=(env)
  # Ansible is detected from any ANSIBLE_* variable, so drop the caller's.
  for name in ${(k)parameters[(I)ANSIBLE_*]}; do
    env_args+=(-u "$name")
  done
  env_args+=(
    -u _SLICK_PROMPT_JOBS
    -u BAO_ADDR
    -u VAULT_ADDR
    -u AI_AGENT
    -u CLAUDECODE
    -u CODEX_SESSION_ID
    -u CODEX_THREAD_ID
    -u AWS_ACCESS_KEY_ID
    -u AWS_DEFAULT_REGION
    -u AWS_PROFILE
    -u AWS_REGION
    -u AWS_SECRET_ACCESS_KEY
    -u AWS_SESSION_TOKEN
    -u DEVPOD
    -u DEVPOD_WORKSPACE_ID
    -u SSHPOD
    -u SSHPOD_WORKSPACE_ID
    -u KUBECONFIG
    -u VIRTUAL_ENV
    -u VIRTUAL_ENV_PROMPT
    -u PYENV_VERSION
    -u PIPENV_ACTIVE
    -u PIPENV_ACTIVE_COLOR
    -u SLICK_TEST_TOOLBOXENV_PATH
    -u SLICK_TEST_CONTAINERENV_PATH
    SLICK_PROMPT_AGENT=0
    SLICK_PROMPT_PLAIN="${SLICK_PROMPT_PLAIN:-0}"
    "$@"
    "$SLICK_BIN"
    prompt
    -e "${PREVIEW_ELAPSED:-$SLICK_PREVIEW_ELAPSED}"
    -r "${PREVIEW_RETURN:-0}"
    -k "${PREVIEW_KEYMAP:-main}"
    -d "${PREVIEW_DATA:-$PROMPT_DATA}"
  )

  "${env_args[@]}"
}

show_example() {
  local title=$1
  shift
  local rendered

  print -P -- "%B${title}%b"
  rendered=$(render_prompt "$@")
  print -P -- "$rendered"
  print
}

show_offline() {
  local PREVIEW_DATA=$(prompt_data false true)
  show_example "Git remote unreachable (SSH connection refused)"
}

show_worktree() {
  local PREVIEW_WORKTREES=2
  local PREVIEW_DATA=$(prompt_data false false)
  show_example "Linked worktrees (2)"
  local PREVIEW_BRANCH=HEAD PREVIEW_DETACHED_COMMIT=a31c42f
  PREVIEW_DATA=$(prompt_data false false)
  show_example "Detached checkout"
}

show_sshpod_font_example() {
  show_example "$1" \
    SSHPOD=true \
    SSHPOD_WORKSPACE_ID="$SLICK_PREVIEW_SSHPOD_NAME" \
    SLICK_PROMPT_PLAIN=0 \
    SLICK_PROMPT_SSHPOD_SYMBOL="$2"
}

show_fonts() {
  local PREVIEW_DATA=$(prompt_data false false)
  local hexagon=${SLICK_PREVIEW_SSHPOD_HEXAGON_SYMBOL:-$'\U000F8000'}
  show_sshpod_font_example "SSHPod (Octicons terminal)" $'\uf489'
  show_sshpod_font_example "SSHPod (Terminal Hexagon)" "$hexagon"
}

show_jobs() {
  local PREVIEW_DATA=$(prompt_data false false)
  show_example "No background jobs"
  show_example "One running job" SLICK_PROMPT_JOBS=1 _SLICK_PROMPT_JOBS=1:0
  show_example "One running job and one stopped job" SLICK_PROMPT_JOBS=1 _SLICK_PROMPT_JOBS=1:1
  show_example "One stopped job" SLICK_PROMPT_JOBS=1 _SLICK_PROMPT_JOBS=0:1
}

show_examples() {
  local kubeconfig
  kubeconfig=$(preview_kubeconfig)

  print -P -- "%BPrompt Preview%b"
  print

  show_example "Base"
  show_offline
  show_example "Toolbx" \
    SLICK_TEST_TOOLBOXENV_PATH="$TOOLBOX_TMP/.toolboxenv" \
    SLICK_TEST_CONTAINERENV_PATH="$TOOLBOX_TMP/.containerenv"
  show_example "Toolbx + OpenBao / Vault" \
    SLICK_TEST_TOOLBOXENV_PATH="$TOOLBOX_TMP/.toolboxenv" \
    SLICK_TEST_CONTAINERENV_PATH="$TOOLBOX_TMP/.containerenv" \
    BAO_ADDR=https://vault.prod.example:8200
  show_example "DevPod" \
    DEVPOD=true \
    DEVPOD_WORKSPACE_ID="$SLICK_PREVIEW_DEVPOD_NAME"
  show_example "SSHPod" \
    SSHPOD=true \
    SSHPOD_WORKSPACE_ID="$SLICK_PREVIEW_SSHPOD_NAME"
  show_example "AWS (profile)" \
    AWS_PROFILE="$SLICK_PREVIEW_AWS_PROFILE"
  show_example "AWS (region fallback)" \
    AWS_REGION="$SLICK_PREVIEW_AWS_REGION"
  show_example "Kubernetes (file name, no current context)" \
    KUBECONFIG="$SLICK_PREVIEW_KUBECONFIG_PRIMARY"
  show_example "Kubernetes (current context, shortened)" \
    KUBECONFIG="$TOOLBOX_TMP/kubeconfig"
  show_example "Kubernetes (current context, full name)" \
    KUBECONFIG="$TOOLBOX_TMP/kubeconfig" \
    SLICK_PROMPT_K8S_FULL_CONTEXT=1
  show_example "Kubernetes (multi-file)" \
    KUBECONFIG="$kubeconfig"
  show_example "Toolbx + Python" \
    SLICK_TEST_TOOLBOXENV_PATH="$TOOLBOX_TMP/.toolboxenv" \
    SLICK_TEST_CONTAINERENV_PATH="$TOOLBOX_TMP/.containerenv" \
    VIRTUAL_ENV="/tmp/venvs/$SLICK_PREVIEW_PYTHON_ENV"
  show_example "DevPod + AWS + Kubernetes" \
    DEVPOD=true \
    DEVPOD_WORKSPACE_ID="$SLICK_PREVIEW_DEVPOD_NAME" \
    AWS_REGION="$SLICK_PREVIEW_AWS_REGION" \
    KUBECONFIG="$kubeconfig"
  show_example "Toolbx + AWS + Kubernetes + Python" \
    SLICK_TEST_TOOLBOXENV_PATH="$TOOLBOX_TMP/.toolboxenv" \
    SLICK_TEST_CONTAINERENV_PATH="$TOOLBOX_TMP/.containerenv" \
    AWS_PROFILE="$SLICK_PREVIEW_AWS_PROFILE" \
    KUBECONFIG="$kubeconfig" \
    VIRTUAL_ENV="/tmp/venvs/$SLICK_PREVIEW_PYTHON_ENV"
  show_example "Ansible" \
    ANSIBLE_REMOTE_USER=preview
  show_example "Ansible (inventory)" \
    ANSIBLE_INVENTORY="$SLICK_PREVIEW_ANSIBLE_INVENTORY"
  show_example "Coding agent" \
    SLICK_PROMPT_AGENT="$SLICK_PREVIEW_AGENT"

  local -a everything
  everything=(
    SLICK_PROMPT_AGENT="$SLICK_PREVIEW_AGENT"
    SLICK_TEST_TOOLBOXENV_PATH="$TOOLBOX_TMP/.toolboxenv"
    SLICK_TEST_CONTAINERENV_PATH="$TOOLBOX_TMP/.containerenv"
    DEVPOD=true
    DEVPOD_WORKSPACE_ID="$SLICK_PREVIEW_DEVPOD_NAME"
    SSHPOD=true
    SSHPOD_WORKSPACE_ID="$SLICK_PREVIEW_SSHPOD_NAME"
    AWS_PROFILE="$SLICK_PREVIEW_AWS_PROFILE"
    BAO_ADDR=https://vault.prod.example:8200
    KUBECONFIG="$SLICK_PREVIEW_KUBECONFIG_PRIMARY"
    ANSIBLE_INVENTORY="$SLICK_PREVIEW_ANSIBLE_INVENTORY"
    VIRTUAL_ENV="/tmp/venvs/$SLICK_PREVIEW_PYTHON_ENV"
  )

  PREVIEW_DATA=$(prompt_data false false "$BEHIND" "$AHEAD")
  show_example "Git remote (behind and ahead)"
  PREVIEW_DATA=$(prompt_data true false "$BEHIND" "$AHEAD")
  show_example "Git remote (authentication failed)"

  PREVIEW_BRANCH=main
  PREVIEW_DATA=$(prompt_data false false)
  show_example "Main branch"
  PREVIEW_BRANCH=''

  PREVIEW_ACTION=rebase
  PREVIEW_STAGED=true
  PREVIEW_DATA=$(prompt_data false false)
  show_example "Staged changes during a rebase"
  PREVIEW_ACTION=''
  PREVIEW_STAGED=''

  PREVIEW_STATUS='UU 1 M 2 A 1 D 3 R 1 ?? 4'
  PREVIEW_DATA=$(prompt_data false false)
  show_example "Working tree changes (conflict, modified, added, deleted, renamed, untracked)"
  show_example "Working tree changes (letters style)" \
    SLICK_PROMPT_GIT_STATUS_STYLE=letters
  PREVIEW_STATUS=''

  show_worktree

  PREVIEW_STASH=2
  PREVIEW_DATA=$(prompt_data false false)
  show_example "Stashed changes (2 stashes)"
  PREVIEW_STASH=''

  PREVIEW_STATUS='M 3 ?? 2'
  PREVIEW_STAGED=true
  PREVIEW_STASH=1
  PREVIEW_ELAPSED=75
  PREVIEW_DATA=$(prompt_data false false "$BEHIND" "$AHEAD")
  show_example "Git details: local | remote | elapsed time"
  PREVIEW_DATA=$(prompt_data false false)
  show_example "Git details: local | elapsed time"
  PREVIEW_STATUS=''
  PREVIEW_STAGED=''
  PREVIEW_STASH=''
  PREVIEW_ELAPSED=''

  PREVIEW_DATA=$(prompt_data false false)
  PREVIEW_RETURN=130
  show_example "Previous command failed (exit status 130)"
  PREVIEW_RETURN=''
  PREVIEW_KEYMAP=vicmd
  show_example "Vi command mode"
  PREVIEW_KEYMAP=''

  PREVIEW_ELAPSED=75
  show_example "Slow command (elapsed time)"

  PREVIEW_DATA=$(prompt_data true false "$BEHIND" "$AHEAD")
  show_example "Everything" "${everything[@]}"
  show_example "Everything (short context)" "${everything[@]}" \
    SLICK_PROMPT_SHORT_CONTEXT=1
  # The remote markers are built by this script: use the classic arrows too.
  PREVIEW_DATA=$(SLICK_PROMPT_THEME=classic; prompt_data true false \
    "$(setting GIT_REMOTE_BEHIND)2" "$(setting GIT_REMOTE_AHEAD)1")
  show_example "Everything (classic theme)" "${everything[@]}" \
    SLICK_PROMPT_THEME=classic
  PREVIEW_DATA=$(prompt_data true false "$BEHIND" "$AHEAD")
  show_example "Everything (plain mode, as an agent reads it)" "${everything[@]}" \
    SLICK_PROMPT_PLAIN=1
  PREVIEW_DATA=''
  PREVIEW_ELAPSED=''

  show_symbols
  if [[ -n ${SLICK_PREVIEW_SSHPOD_HEXAGON_SYMBOL:-} ]]; then
    show_sshpod_font_example "SSHPod (Terminal Hexagon)" "$SLICK_PREVIEW_SSHPOD_HEXAGON_SYMBOL"
  fi
}

# One line per symbol, in its color, as slick would use it right now.
show_symbols() {
  local label symbol color row
  local -a rows
  rows=(
    'Coding agent:AGENT_SYMBOL:AGENT_COLOR'
    'Toolbx:TOOLBOX_SYMBOL:TOOLBOX_COLOR'
    'DevPod:DEVPOD_SYMBOL:DEVPOD_COLOR'
    'SSHPod:SSHPOD_SYMBOL:SSHPOD_COLOR'
    'AWS:AWS_SYMBOL:AWS_COLOR'
    'OpenBao:BAO_SYMBOL:BAO_COLOR'
    'Kubernetes:K8S_SYMBOL:K8S_COLOR'
    'Ansible:ANSIBLE_SYMBOL:ANSIBLE_COLOR'
    'Python:PYTHON_ENV_SYMBOL:PYTHON_ENV_COLOR'
    'Git branch:GIT_BRANCH_SYMBOL:GIT_BRANCH_SYMBOL_COLOR'
    'Git ahead:GIT_REMOTE_AHEAD:GIT_REMOTE_COLOR'
    'Git behind:GIT_REMOTE_BEHIND:GIT_REMOTE_COLOR'
    'Git authentication failed:GIT_AUTH_SYMBOL:GIT_AUTH_COLOR'
    'Git remote unreachable:GIT_OFFLINE_SYMBOL:GIT_OFFLINE_COLOR'
    'Git linked worktrees:GIT_WORKTREE_SYMBOL:GIT_WORKTREE_COLOR'
    'Git stash count:GIT_STASH_SYMBOL:GIT_STASH_COLOR'
    'Elapsed time:TIME_ELAPSED_SYMBOL:TIME_ELAPSED_COLOR'
    'Prompt:SYMBOL:SYMBOL_COLOR'
    'Vi command mode:VICMD_SYMBOL:VICMD_COLOR'
    'Root:ROOT_SYMBOL:ROOT_COLOR'
  )

  print -P -- "%BSymbols%b"
  if is_classic_theme; then
    print -r -- "(not listed with the classic theme; the examples above show them)"
    print
    return
  fi
  for row in $rows; do
    label=${row%%:*}
    symbol=$(setting "${${row#*:}%%:*}")
    color=$(setting "${row##*:}")
    if [[ $color == gradient ]]; then
      color='#2DD4BF'
    fi
    # %% keeps a literal percent sign in the symbol from being expanded.
    print -P -- "%F{${color}}${symbol//\%/%%}%f  ${(r:28:)label} SLICK_PROMPT_${${row#*:}%%:*}"
  done
  # The signs of the git status, each in its color from the list setting.
  local -A status_colors
  local entry default_color=$(setting GIT_STATUS_COLOR)
  # Read as the binary reads it: name=color entries, names trimmed and
  # compared without case, values trimmed, the first entry of a name wins.
  local name
  for entry in ${(s:,:)$(setting GIT_STATUS_COLORS)}; do
    [[ $entry == *=* ]] || continue
    name=${(L)${${entry%%=*}##[[:space:]]#}%%[[:space:]]#}
    (( ${+status_colors[$name]} )) && continue
    status_colors[$name]=${${${entry#*=}##[[:space:]]#}%%[[:space:]]#}
  done
  for row in '×:conflict' '~:modified' '+:added' '-:deleted' '»:renamed' '?:untracked'; do
    label="Git status: ${row#*:}"
    color=${status_colors[${row#*:}]-$default_color}
    print -P -- "%F{${color}}${row%%:*}%f  ${(r:28:)label} SLICK_PROMPT_GIT_STATUS_COLORS"
  done
  print
}

main() {
  local mode=${1:-once}

  case "$mode" in
    once|offline|worktree|fonts|jobs)
      ;;
    --watch)
      ;;
    -h|--help)
      usage
      return 0
      ;;
    *)
      usage >&2
      return 1
      ;;
  esac

  cd "$ROOT_DIR"
  ensure_binary
  if [[ "$mode" == offline ]]; then
    show_offline
    return
  fi
  if [[ "$mode" == worktree ]]; then
    show_worktree
    return
  fi
  if [[ "$mode" == fonts ]]; then
    show_fonts
    return
  fi
  if [[ "$mode" == jobs ]]; then
    show_jobs
    return
  fi
  setup_toolbox_fixture
  if ! is_classic_theme; then
    load_preview_defaults
  fi
  init_data

  if [[ "$mode" == --watch ]]; then
    while true; do
      clear
      show_examples
      print -r -- "Refreshing every ${SLICK_PREVIEW_INTERVAL}s. Press Ctrl-C to exit."
      sleep "$SLICK_PREVIEW_INTERVAL"
    done
  else
    show_examples
  fi
}

main "$@"
