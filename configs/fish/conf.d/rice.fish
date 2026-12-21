if not status is-interactive
    return
end

set -g fish_greeting
set -g fish_color_normal e4edf7
set -g fish_color_command 6ce1ca
set -g fish_color_param cbd9ea
set -g fish_color_option 90baff
set -g fish_color_quote f4cb86
set -g fish_color_error ff9aab
set -g fish_color_autosuggestion 788da6
set -g fish_color_comment 9cacc1
set -g fish_color_operator c7a6ff
set -g fish_pager_color_prefix 6ce1ca --bold
set -g fish_pager_color_description 9cacc1
if test "$LIBGL_ALWAYS_SOFTWARE" != 1
    set -g __fish_git_prompt_showdirtystate 1
end
set -g __fish_git_prompt_color_branch c7a6ff
set -g __fish_git_prompt_color_dirtystate f4cb86

function fish_prompt
    set -l last_status $status
    if set -q SSH_CONNECTION
        set_color 9cacc1
        printf '%s@%s ' (whoami) (prompt_hostname)
    end
    set_color --bold 90baff
    printf '%s' (prompt_pwd --dir-length=2)
    set_color normal
    fish_git_prompt '  · %s'
    if test $last_status -ne 0
        set_color ff9aab
        printf '  %d' $last_status
    end
    set_color 6ce1ca
    printf ' ❯ '
    set_color normal
end
