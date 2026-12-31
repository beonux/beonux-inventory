# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: MIT OR Apache-2.0
_beonux_inventory() {
    COMPREPLY=()
    local word=${COMP_WORDS[COMP_CWORD]}
    case ${COMP_WORDS[COMP_CWORD - 1]} in
    --file) mapfile -t COMPREPLY < <(compgen -f -- "$word") ;;
    --language) mapfile -t COMPREPLY < <(compgen -W 'en fr' -- "$word") ;;
    --most) ;;
    *) mapfile -t COMPREPLY < <(compgen -W '--file --language --most --version --help' -- "$word") ;;
    esac
}
complete -o filenames -F _beonux_inventory beonux-inventory
