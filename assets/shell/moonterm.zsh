# MoonTerm Shell Integration for Zsh
# This file should be sourced in your ~/.zshrc
# It enables OSC 133 shell integration for command lifecycle tracking

if [[ "$MOONTERM_SHELL_INTEGRATION" != "1" ]]; then
    return
fi

# Prevent double-sourcing
if [[ -n "$__moonterm_shell_integration_loaded" ]]; then
    return
fi
__moonterm_shell_integration_loaded=1

# OSC 133 markers:
# A = Prompt start (shell is displaying prompt)
# B = Command input start (user is typing)
# C = Command executing (command has been submitted)
# D;code = Command finished with exit code

__moonterm_precmd_initialized=0
__moonterm_precmd() {
    local exit_code=$?
    # Only emit D marker after the first prompt (not on shell startup)
    if [[ "$__moonterm_precmd_initialized" == "1" ]]; then
        # Report command finished with exit code
        printf '\e]133;D;%d\a' "$exit_code"
    fi
    __moonterm_precmd_initialized=1
    # Report prompt start
    printf '\e]133;A\a'
}

__moonterm_preexec() {
    # Report command executing
    printf '\e]133;C\a'
}

# Hook into zsh's precmd and preexec
precmd_functions+=(__moonterm_precmd)
preexec_functions+=(__moonterm_preexec)

# Report command input start when line editor initializes
# Preserve any existing zle-line-init widget
if (( ${+widgets[zle-line-init]} )); then
    zle -A zle-line-init __moonterm_orig_zle_line_init
fi
__moonterm_zle_line_init() {
    printf '\e]133;B\a'
    # Call original widget if it existed
    if (( ${+widgets[__moonterm_orig_zle_line_init]} )); then
        zle __moonterm_orig_zle_line_init
    fi
}
zle -N zle-line-init __moonterm_zle_line_init

# OSC 7: Report current working directory on directory change
__moonterm_urlencode_path() {
    local path="$1"
    local encoded=""
    local i char
    for ((i = 1; i <= ${#path}; i++)); do
        char="${path[i]}"
        case "$char" in
            [a-zA-Z0-9._~/-]) encoded+="$char" ;;
            *) encoded+=$(printf '%%%02X' "'$char") ;;
        esac
    done
    printf '%s' "$encoded"
}
__moonterm_report_cwd() {
    local encoded_path
    encoded_path=$(__moonterm_urlencode_path "$PWD")
    printf '\e]7;file://%s%s\a' "${HOST:-$(hostname)}" "$encoded_path"
}
chpwd_functions+=(__moonterm_report_cwd)

# Report initial directory
__moonterm_report_cwd
