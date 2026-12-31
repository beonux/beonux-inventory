# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: MIT OR Apache-2.0
complete -c beonux-inventory -f
complete -c beonux-inventory -l file -r -F -d 'Read another list'
complete -c beonux-inventory -l language -x -a 'en fr' -d 'The language of the answers'
complete -c beonux-inventory -l most -x -d 'The most parts to write'
complete -c beonux-inventory -l version -d 'Write the version'
complete -c beonux-inventory -l help -d 'Write a short help'
