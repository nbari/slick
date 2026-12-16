#!/usr/bin/env zsh
# Canonical sourceable loader for slick prompt

if [[ ! -o interactive ]]; then
    return 0 2>/dev/null || exit 0
fi

# Detect slick binary location (use absolute paths)
if [[ -n "${SLICK_PATH:-}" && -x "${SLICK_PATH}" ]]; then
    :
elif command -v slick &> /dev/null; then
    SLICK_PATH="$(command -v slick)"
elif [[ -x "$HOME/.cargo/bin/slick" ]]; then
    SLICK_PATH="$HOME/.cargo/bin/slick"
else
    return 0 2>/dev/null || exit 0
fi

SLICK_PATH=${SLICK_PATH:a}

function slick_prompt_install_widget {
    local widget=$1
    local function_name=$2
    local backup_widget=$3
    local current_widget=${widgets[$widget]-}

    if [[ -n "$backup_widget" && -n "$current_widget" && "$current_widget" != "user:$function_name" ]]; then
        zle -A "$widget" "$backup_widget"
    fi

    zle -N "$widget" "$function_name"
}

# Clean up previous instances (safe for re-sourcing)
autoload -Uz add-zsh-hook
add-zsh-hook -D precmd slick_prompt_precmd
add-zsh-hook -D preexec slick_prompt_preexec

# Load required modules
zmodload zsh/datetime

# Register hooks
add-zsh-hook precmd slick_prompt_precmd
add-zsh-hook preexec slick_prompt_preexec

# Register zle widgets while preserving any existing wrappers
slick_prompt_install_widget zle-keymap-select slick_prompt_zle_keymap_select slick_prompt_original_zle_keymap_select
slick_prompt_install_widget zle-line-init slick_prompt_zle_line_init slick_prompt_original_zle_line_init
slick_prompt_install_widget accept-line slick_prompt_accept_line slick_prompt_original_accept_line

# Set only for the one render inside slick_prompt_set_prompt; an inherited
# value would make a direct slick_prompt_render call replace the shell.
unset slick_prompt_render_exec

# Global variables
typeset -g slick_prompt_data
typeset -g slick_prompt_fd
typeset -g slick_prompt_timestamp
typeset -g slick_prompt_elapsed
typeset -g slick_prompt_now
typeset -g slick_prompt_job_counts=''
typeset -gi slick_prompt_exit_status=${slick_prompt_exit_status:-0}
typeset -gi slick_prompt_dollar_psvar_index=${slick_prompt_dollar_psvar_index:-0}
typeset -gi slick_prompt_backtick_psvar_index=${slick_prompt_backtick_psvar_index:-0}
typeset -gi slick_prompt_backslash_psvar_index=${slick_prompt_backslash_psvar_index:-0}

# %Nv inserts psvar values after PROMPT_SUBST, so stored prompts stay safe across option changes.
function slick_prompt_literal_psvars_valid {
    emulate -L zsh

    (( slick_prompt_dollar_psvar_index >= 1 &&
       slick_prompt_backtick_psvar_index >= 1 &&
       slick_prompt_backslash_psvar_index >= 1 )) &&
        [[ "${psvar[$slick_prompt_dollar_psvar_index]-}" == '$' &&
           "${psvar[$slick_prompt_backtick_psvar_index]-}" == '`' &&
           "${psvar[$slick_prompt_backslash_psvar_index]-}" == '\' ]]
}

function slick_prompt_install_literal_psvars {
    emulate -L zsh

    if slick_prompt_literal_psvars_valid; then
        return
    fi

    psvar+=('$' '`' '\')
    slick_prompt_dollar_psvar_index=$(( ${#psvar} - 2 ))
    slick_prompt_backtick_psvar_index=$(( ${#psvar} - 1 ))
    slick_prompt_backslash_psvar_index=${#psvar}
}

slick_prompt_install_literal_psvars

# Mirrors the binary's plain-mode rule: forced on/off by SLICK_PROMPT_PLAIN,
# otherwise on when a coding agent started this shell.
function slick_prompt_plain_enabled {
    case "${SLICK_PROMPT_PLAIN:-auto}" in
        1|true|yes|on) return 0 ;;
        0|false|no|off) return 1 ;;
    esac

    case "${SLICK_PROMPT_AGENT:-}" in
        0|false|no|off) return 1 ;;
        ?*) return 0 ;;
    esac

    [[ -n "${CODEX_SESSION_ID:-}${CODEX_THREAD_ID:-}${CLAUDECODE:-}${AI_AGENT:-}" ]]
}

function slick_prompt_transient_enabled {
    [[ "${SLICK_PROMPT_TRANSIENT:-1}" != "0" ]] && ! slick_prompt_plain_enabled
}

# Sets slick_prompt_now to the current time. Callers read that variable
# instead of capturing output, which would fork a subshell on every command
# line. It is not REPLY: widgets chained after slick's may use that.
function slick_prompt_set_timestamp {
    emulate -L zsh

    if [[ "${SLICK_PROMPT_SHORT_TIMESTAMP:-0}" == "1" ]]; then
        strftime -s slick_prompt_now '%H:%M:%S' $EPOCHSECONDS
    else
        strftime -s slick_prompt_now '%Y-%m-%dT%H:%M:%S%z' $EPOCHSECONDS
        slick_prompt_now="${slick_prompt_now[1,-3]}:${slick_prompt_now[-2,-1]}"
    fi
}

function slick_prompt_rfc3339_timestamp {
    slick_prompt_set_timestamp
    print -r -- "$slick_prompt_now"
}

function slick_prompt_render {
    emulate -L zsh

    local -x _SLICK_PROMPT_JOBS="$slick_prompt_job_counts"
    local exit_status=${1:-0}
    local transient=${2:-0}
    local transient_timestamp=${3:-}
    local -a args

    args=(
        "$SLICK_PATH"
        prompt
        -k "${KEYMAP:-main}"
        -r "$exit_status"
        -d "${slick_prompt_data:-}"
    )

    if [[ -n "${slick_prompt_elapsed:-}" ]]; then
        args+=(-e "$slick_prompt_elapsed")
    fi

    if [[ "$transient" == 1 ]]; then
        args+=(--transient)
        if [[ -n "$transient_timestamp" ]]; then
            args+=(--transient-timestamp "$transient_timestamp")
        fi
    fi

    # slick_prompt_set_prompt calls this inside a command substitution, whose
    # subshell has nothing left to do: replace it with slick and save a fork.
    # The variable holds the subshell level of that caller, so this happens
    # only in a subshell below it and never in the shell that set it.
    if [[ "${slick_prompt_render_exec:-}" == <-> ]] && (( ZSH_SUBSHELL > slick_prompt_render_exec )); then
        _SLICK_PROMPT_PSVAR_DOLLAR="$slick_prompt_dollar_psvar_index" \
        _SLICK_PROMPT_PSVAR_BACKTICK="$slick_prompt_backtick_psvar_index" \
        _SLICK_PROMPT_PSVAR_BACKSLASH="$slick_prompt_backslash_psvar_index" \
            exec "${args[@]}"
    fi

    _SLICK_PROMPT_PSVAR_DOLLAR="$slick_prompt_dollar_psvar_index" \
    _SLICK_PROMPT_PSVAR_BACKTICK="$slick_prompt_backtick_psvar_index" \
    _SLICK_PROMPT_PSVAR_BACKSLASH="$slick_prompt_backslash_psvar_index" \
        "${args[@]}"
}

function slick_prompt_set_prompt {
    slick_prompt_install_literal_psvars
    local level=$ZSH_SUBSHELL
    PROMPT=$(slick_prompt_render_exec=$level slick_prompt_render "$@")
}

function slick_prompt_refresh {
    local line

    # Read ONE line per callback (non-blocking!)
    # ZSH will call this function again if there's more data
    if read -r -u $1 line; then
        # An unchanged payload (a clean repo sends the same data twice) would
        # render the same prompt again, so skip the render and the repaint.
        # Another hook may have replaced psvar since; then PROMPT must be rebuilt.
        # An empty PROMPT means the previous render failed, so try again.
        if [[ "$line" == "$slick_prompt_data" && -n "$PROMPT" ]] && slick_prompt_literal_psvars_valid; then
            return
        fi
        slick_prompt_data="$line"
        slick_prompt_set_prompt "$slick_prompt_exit_status"
        zle && zle reset-prompt
        return  # RETURN immediately - don't block! Handler will be called again for next line
    fi

    # No more data - close fd and remove handler
    # The elapsed time belongs to the live prompt, including later keymap redraws.
    zle -F $1
    exec {1}<&-

    # Reset global fd if it matches
    if [[ "$1" == "${slick_prompt_fd-}" ]]; then
        unset slick_prompt_fd
    fi
}

function slick_prompt_zle_line_init {
    slick_prompt_set_prompt "$slick_prompt_exit_status"
    zle && zle reset-prompt

    if [[ -n ${widgets[slick_prompt_original_zle_line_init]-} ]]; then
        zle slick_prompt_original_zle_line_init
        if ! slick_prompt_literal_psvars_valid; then
            slick_prompt_set_prompt "$slick_prompt_exit_status"
            zle && zle reset-prompt
        fi
    fi
}

function slick_prompt_zle_keymap_select {
    slick_prompt_set_prompt "$slick_prompt_exit_status"
    zle && zle reset-prompt

    if [[ -n ${widgets[slick_prompt_original_zle_keymap_select]-} ]]; then
        zle slick_prompt_original_zle_keymap_select
        if ! slick_prompt_literal_psvars_valid; then
            slick_prompt_set_prompt "$slick_prompt_exit_status"
            zle && zle reset-prompt
        fi
    fi
}

function slick_prompt_accept_line {
    local transient=0
    local transient_timestamp

    if slick_prompt_transient_enabled; then
        transient=1
        slick_prompt_set_timestamp
        transient_timestamp=$slick_prompt_now
        slick_prompt_set_prompt "$slick_prompt_exit_status" 1 "$transient_timestamp"
        zle reset-prompt
    fi

    if [[ -n ${widgets[slick_prompt_original_accept_line]-} ]]; then
        zle slick_prompt_original_accept_line
    else
        zle .accept-line
    fi

    if ! slick_prompt_literal_psvars_valid; then
        slick_prompt_set_prompt "$slick_prompt_exit_status" "$transient" "$transient_timestamp"
    fi
}

function slick_prompt_collect_jobs {
    emulate -L zsh

    slick_prompt_job_counts=''
    [[ "${SLICK_PROMPT_JOBS:-1}" == 0 ]] && return 0
    if (( ! ${+jobstates} )); then
        zmodload -F zsh/parameter p:jobstates 2>/dev/null || return 0
    fi
    (( ${#jobstates} )) || return 0

    local state
    local -i running=0 stopped=0
    for state in "${jobstates[@]}"; do
        case "$state" in
            running:*) (( ++running )) ;;
            suspended:*) (( ++stopped )) ;;
        esac
    done
    if (( running || stopped )); then
        slick_prompt_job_counts="${running}:${stopped}"
    fi
}

function slick_prompt_precmd() {
    slick_prompt_exit_status=$?
    slick_prompt_data=""
    # Capture once in the interactive shell for the live prompt and its redraws.
    slick_prompt_collect_jobs

    # Clean up any lingering fd from previous prompt
    if [[ -n "${slick_prompt_fd-}" ]]; then
        zle -F $slick_prompt_fd
        exec {slick_prompt_fd}<&-
        unset slick_prompt_fd
    fi

    # Calculate elapsed time ONCE here (avoids flickering across multiple render phases)
    # If timestamp is set (command was run), calculate elapsed seconds
    # Otherwise, leave it unset (no command was run, e.g., just pressed enter)
    if [[ -n "${slick_prompt_timestamp-}" ]]; then
        slick_prompt_elapsed=$(( EPOCHSECONDS - slick_prompt_timestamp ))
        unset slick_prompt_timestamp
        # Ensure elapsed time is never negative (can happen with clock adjustments)
        [[ $slick_prompt_elapsed -lt 0 ]] && slick_prompt_elapsed=0
    else
        unset slick_prompt_elapsed
    fi

    exec {slick_prompt_fd}< <($SLICK_PATH precmd)
    zle -F $slick_prompt_fd slick_prompt_refresh
}

function slick_prompt_preexec() {
    # Kill any running async prompt immediately so it doesn't mess up command output
    if [[ -n "${slick_prompt_fd-}" ]]; then
        zle -F $slick_prompt_fd
        exec {slick_prompt_fd}<&-
        unset slick_prompt_fd
    fi

    slick_prompt_timestamp=$EPOCHSECONDS
}
