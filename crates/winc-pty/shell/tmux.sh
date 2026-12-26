tmux=$1
session=$2
shift 2
title='#{?#{&&:#{pane_title},#{!=:#{pane_title},#{host}}},#{pane_title},#{pane_current_command}}'
exec "$tmux" new-session -A -s "$session" "$@" \
  \; set-option -t "=$session:" status off \
  \; set-option -t "=$session:" status-interval 1 \
  \; set-option -t "=$session:" set-titles-string "$title" \
  \; set-option -t "=$session:" set-titles on
