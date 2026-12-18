#!/usr/bin/env bash
set -euo pipefail

usage() {
    cat <<'HELP'
Использование: ./install.sh [--dry-run | --apply] [ГРУППА ...]
Группы: base, desktop, audio, network, bluetooth (по умолчанию только base).
Без --apply выводится план. Явный список групп заменяет список по умолчанию.
Примеры:
  ./install.sh
  ./install.sh --dry-run base desktop
  ./install.sh --apply bluetooth
HELP
}

die() { printf 'Ошибка: %s\n' "$*" >&2; exit 1; }

mode=''
groups=()
for arg in "$@"; do
    case "$arg" in
        -h|--help) usage; exit 0 ;;
        --apply|--dry-run)
            [[ -z "$mode" || "$mode" == "$arg" ]] || die 'Выберите один режим.'
            mode=$arg ;;
        base|desktop|audio|network|bluetooth) groups+=("$arg") ;;
        *) die "Неизвестный аргумент: $arg (см. --help)." ;;
    esac
done
mode=${mode:---dry-run}
if (( ${#groups[@]} == 0 )); then groups=(base); fi

manifest="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)/install/packages.conf"
[[ -r "$manifest" ]] || die "Не удалось открыть $manifest"

on_arch=false
if [[ -r /etc/os-release ]] && ( . /etc/os-release; [[ ${ID:-} == arch ]] ) && command -v pacman >/dev/null; then
    on_arch=true
elif [[ "$mode" == --apply ]]; then
    die 'Для установки требуется Arch Linux с pacman.'
fi

declare -A installed=() selected=() found=()
if [[ "$on_arch" == true ]]; then
    inventory=$(pacman -Qq) || die 'Не удалось прочитать локальную базу pacman.'
    while IFS= read -r pkg; do
        if [[ -n "$pkg" ]]; then installed["$pkg"]=1; fi
    done <<< "$inventory"
else
    printf 'Предпросмотр вне Arch Linux. Наличие пакетов на целевой машине неизвестно.\n'
fi

targets=()
printf '%-12s %-28s %s\n' 'Группа' 'Пакет' 'Состояние / назначение'
while read -r group pkg description || [[ -n "$group" ]]; do
    [[ -n "$group" && "$group" != \#* ]] || continue
    for requested in "${groups[@]}"; do
        [[ "$group" == "$requested" ]] || continue
        [[ "$pkg" =~ ^[a-z0-9][a-z0-9@._+-]*$ && -n "$description" ]] || die "Некорректная запись: $group $pkg"
        found["$group"]=1
        [[ -z ${selected[$pkg]:-} ]] || break
        selected["$pkg"]=1
        if [[ -n ${installed[$pkg]:-} ]]; then
            state='установлен'
        else
            state='к установке'
            if [[ "$on_arch" == false ]]; then state='в манифесте'; fi
            targets+=("$pkg")
        fi
        printf '%-12s %-28s %s — %s\n' "$group" "$pkg" "$state" "$description"
        break
    done
done < "$manifest"
for group in "${groups[@]}"; do
    [[ -n ${found[$group]:-} ]] || die "В манифесте отсутствует группа $group."
done
if (( ${#targets[@]} == 0 )); then
    printf 'Все выбранные пакеты уже установлены.\n'
    exit 0
fi

cmd=(pacman -Syu --needed "${targets[@]}")
printf '\nКоманда на целевой системе:'
printf ' %q' "${cmd[@]}"
printf '\n-Syu включает полное обновление системы. Зависимости, обновления и конфликты рассчитает pacman.\n'
if [[ "$mode" == --dry-run ]]; then exit 0; fi
[[ -t 0 ]] || die 'Для подтверждения установки нужен интерактивный терминал.'
if (( EUID != 0 )); then
    command -v sudo >/dev/null || die 'Запустите --apply от root или установите sudo.'
    cmd=(sudo "${cmd[@]}")
fi
read -r -p 'Начать полное обновление Arch и установку выбранных пакетов? [y/N] ' answer || exit 1
case "$answer" in
    y|Y) exec "${cmd[@]}" ;;
    *) printf 'Отменено.\n' ;;
esac
