tmux=$1
session=$2
shift 2
title='#{?#{&&:#{pane_title},#{!=:#{pane_title},#{host}}},#{pane_title},#{pane_current_command}}'
set -- new-session -A -s "$session" "$@" \
  \; set-option -t "=$session:" @winc-session "$session" \
  \; set-option -t "=$session:" status off \
  \; set-option -t "=$session:" status-interval 1 \
  \; set-option -t "=$session:" set-titles-string "$title" \
  \; set-option -t "=$session:" set-titles on \
  \; if-shell -F -t "=$session:" '#{==:#{prefix},C-b}' 'set-option prefix C-]'
case $("$tmux" list-commands set-hook 2>/dev/null) in
  'set-hook '*'[-B '*)
    set -- "$@" \; set-hook -t "=$session:" -B "@winc-title::$title" 'refresh-client -S'
    ;;
esac
exec "$tmux" "$@"
