# shellcheck shell=sh
# tests/unit/doctor-tools.sh - doctor's tool table against the commands
#
# For each cmd/ file but doctor, every literal tool name in a non-comment
# require, tool or tool_path call must have a row in doctor's _tool_table
# whose command starts with that file's command (cmd/inspect/image:
# "inspect image"). qemu-system-${_tt_qemu} stands for any qemu-system-*.
# Exempt: fzf (bundled in the snap itself, always there) and idiot pkg's
# gpgv, dpkg-deb and patchelf (pkg's own checks report them).

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

table="$(sed -n '/^_tool_table() {/,/^}/p' "${ROOT}/cmd/doctor" | sed -n '/<<EOF$/,/^EOF$/p' | sed '1d;$d')"
missing=''
for f in $(cd "${ROOT}/cmd" && find . -type f ! -name doctor ! -name help | sed 's|^\./||' | sort); do
    cmd="$(printf '%s' "${f}" | tr '/' ' ')"
    # shellcheck disable=SC2013 # tool names, one word each
    # calls, not prose: at the start of a command (a line, after $( or a
    # || && ; |), never in a quoted message
    for t in $(grep -v '^[[:space:]]*#' "${ROOT}/cmd/${f}" | grep -v '^[[:space:]]*\(say\|help_\|die\) ' |
        grep -oE '(^[[:space:]]*|\$\(|\|\| |&& |; |\| )(require|tool|tool_path) [a-z0-9][a-z0-9._-]*' |
        awk '{ print $NF }' | sort -u); do
        case "${t}" in
        fzf | gpgv | dpkg-deb | patchelf) continue ;;
        esac
        printf '%s\n' "${table}" | awk -F'|' -v c="${cmd}" -v t="${t}" '
            (index($1, c) == 1 || index(c, $1) == 1) && ($2 == t || ($2 ~ /^qemu-system-/ && t ~ /^qemu-system-/)) { f = 1 }
            END { exit !f }' || missing="${missing} cmd/${f}:${t}"
    done
done
[ -z "${missing}" ] && ok "doctor-tools: every command's tools have a row in doctor's table" ||
    fail "doctor-tools: no row for${missing}"
