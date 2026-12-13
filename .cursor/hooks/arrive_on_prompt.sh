#!/usr/bin/env bash
#
# ARRIVE prompt-submit hook (ADV-HOOKS-013)
#
# Claude Code / Codex: UserPromptSubmit. Cursor: beforeSubmitPrompt.
# Tells the developer when a prompt names no advance, plan pass or phase and
# so runs without full governance. Never blocks a prompt.
#
# Privacy: the payload (with the prompt) goes to `arrive hooks prompt` on
# stdin and is matched in memory there; this script never logs or stores it.
# Only the resolved reference reaches the activity log.
#
# Output (stdout): the host's reply — Claude Code / Codex:
#   {"systemMessage": "...", "hookSpecificOutput": {...}}; Cursor: {"continue": true}

set -uo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/lib/common.sh"

# A reply that changes nothing, in the host's shape.
neutral_reply() {
    if [[ "${ARRIVE_HOOK_HOST:-cursor}" == "cursor" ]]; then
        echo '{"continue":true}'
    else
        echo '{}'
    fi
}

main() {
    local input=""
    if [[ ! -t 0 ]]; then
        input=$(cat)
    fi
    hook_detect_host "$input"

    if hooks_are_paused; then
        append_hook_activity "beforeSubmitPrompt" "paused" '{"reason":"paused"}'
        neutral_reply
        return 0
    fi
    if ! in_git_repo || ! has_arrive; then
        neutral_reply
        return 0
    fi

    local out
    out=$(printf '%s' "$input" | "$ARRIVE_CLI" hooks prompt --host "$ARRIVE_HOOK_HOST" 2>/dev/null) || {
        append_hook_activity "beforeSubmitPrompt" "error" '{"error":"arrive hooks prompt failed"}'
        neutral_reply
        return 0
    }
    local reply="${out%%$'\n'*}"
    local record="${out#*$'\n'}"
    if [[ -z "$reply" ]]; then
        neutral_reply
        return 0
    fi
    [[ "$record" == "$out" ]] && record='{}'
    append_hook_activity "beforeSubmitPrompt" "ran" "$record"
    echo "$reply"
}

if ! main "$@" 2>/dev/null; then
    neutral_reply
fi
