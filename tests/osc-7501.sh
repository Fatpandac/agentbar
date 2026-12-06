#!/usr/bin/env bash
# Run with a tmux build supporting OSC 7501 on PATH, after cargo build --release.
set -euo pipefail

bin="${1:-target/release/agentbar}"
socket="$(mktemp -d)/sock"
trap 'tmux -S "$socket" kill-server 2>/dev/null || true; rm -rf -- "${socket%/sock}"' EXIT
export TMUX="$socket,0,0"
unset TMUX_PANE

expect() {
  if [[ "$1" != "$2" ]]; then
    printf 'expected: %s\nactual:   %s\n' "$1" "$2" >&2
    exit 1
  fi
}

report() {
  local pane="$1" state="$2" expected="$2" actual
  [[ "$state" != clear ]] || expected=''
  tmux send-keys -t "$pane" -l "printf '\\033]7501;state=$state:app=pi\\007'"
  tmux send-keys -t "$pane" Enter
  for _ in {1..50}; do
    actual="$(tmux display-message -p -t "$pane" '#{pane_program_state}')"
    [[ "$actual" != "$expected" ]] || return 0
    sleep 0.05
  done
  expect "$expected" "$actual"
}

read -r alpha alpha_win <<< "$(tmux -f /dev/null new-session -dPs alpha -F '#{pane_id} #{window_id}' /bin/sh)"
second="$(tmux split-window -dt "$alpha" -PF '#{pane_id}' /bin/sh)"
read -r beta beta_win <<< "$(tmux new-session -dPs beta -F '#{pane_id} #{window_id}' /bin/sh)"
other_win="$(tmux new-window -dt alpha -PF '#{window_id}' /bin/sh)"
report "$alpha" working
report "$second" blocked
report "$beta" error

expect ' 🔔' "$("$bin" win "$alpha_win")"
expect ' 💤' "$("$bin" win "$beta_win")"
expect '' "$("$bin" win "$other_win")"
expect '#[fg=black,bg=green,bold] 1│alpha #[default]─#[fg=white,bg=colour238] 2│beta #[default]─' "$("$bin" alpha)"
expect '#[fg=black,bg=#E5C07B] 1│alpha #[default]─#[fg=black,bg=green,bold] 2│beta #[default]─' "$("$bin" beta)"

report "$second" clear
expect ' ⚡' "$("$bin" win "$alpha_win")"
report "$alpha" clear
expect '' "$("$bin" win "$alpha_win")"
expect '#[fg=black,bg=green,bold] 1│alpha #[default]─#[fg=white,bg=colour238] 2│beta #[default]─' "$("$bin" alpha)"
printf 'PASS: OSC 7501 window/session aggregation, no report, clear and selected tab\n'
