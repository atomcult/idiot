# shellcheck shell=sh
# tests/unit/help.sh - every command's help follows STYLE.md's help rules
#
# Walks cmd/ (and vm's and example's own subcommands) from the source tree
# and checks each --help on stderr: Usage first; a description before the
# first section (a group may start with Subcommands); option rows only
# under Options: or Filters:; Environment and Examples after Options and
# Subcommands, with no prose after them; a group's usage ends
# <subcommand> [args...].

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"

# _help_problem: the first rule the help on stdin breaks, or nothing
_help_problem() {
    awk '
    NR == 1 {
        if ($0 !~ /^Usage: /) { print "no Usage: line first"; bad = 1; exit }
        state = "usage"; next
    }
    # the usage block: the Usage line and its aligned continuations
    state == "usage" && /^       / { next }
    state == "usage" { state = "gap" }
    state == "gap" && /^$/ { next }
    /^[A-Z][A-Za-z ]*:$/ {
        h = $0; sub(/:$/, "", h)
        if (state == "gap") {
            if (h != "Subcommands") { print "no description before " h ":"; bad = 1; exit }
        }
        state = "body"
        if ((h == "Options" || h == "Subcommands") && late) { print h ": after Environment or Examples"; bad = 1; exit }
        if (h == "Environment" || h == "Examples" || h == "Example") late = 1
        next
    }
    state == "gap" { state = "body" }
    /^$/ { h = ""; next }
    late && /^[^ ]/ { print "prose after Environment or Examples: " $0; bad = 1; exit }
    /^  -/ && h != "Options" && h != "Filters" { print "an option outside Options: " $0; bad = 1; exit }
    END { if (!bad && (state == "usage" || state == "gap")) print "no description" }
    '
}

_paths() {
    (cd "${ROOT}/cmd" && find . -mindepth 1 \( -type f -o -type d \) | sed 's|^\./||' |
        awk -F/ '$NF != "help" && $NF !~ /^_/' | tr / ' ' | sort)
    for _s in list stop reset delete snapshot install ack remodel validate control logs ssh console scp vars tpm \
        "snapshot create" "snapshot list" "snapshot restore" "snapshot delete"; do
        echo "vm ${_s}"
    done
    for _s in list add remove drop update; do echo "example ${_s}"; done
}

_paths | while IFS= read -r p; do
    # shellcheck disable=SC2086 # the command's words
    out="$(NO_COLOR=1 idiot ${p} --help 2>&1 >/dev/null </dev/null)"
    why="$(printf '%s\n' "${out}" | _help_problem)"
    if [ -z "${why}" ]; then
        # a group's usage ends <subcommand> [args...]
        u="$(printf '%s\n' "${out}" | grep -m1 '<subcommand>' || :)"
        case "${u}" in
        '' | *'<subcommand> [args...]') ;;
        *) why="group usage: ${u}" ;;
        esac
    fi
    [ -z "${why}" ] && ok "help: idiot ${p}" || fail "help: idiot ${p}: ${why}"
done

# _help_pad counts characters: ASCII without a process, others via tr/wc
pads="$(sh -c '. "${1}/share/common.sh" 2>/dev/null
    for n in abc "--set <h=v>" "é" "日本"; do printf "%s," "$(_help_pad 8 "${n}" | wc -c)"; done' sh "${ROOT}")"
[ "${pads}" = "5,2,7,6," ] &&
    ok "help: names padded by characters, ASCII and not" ||
    fail "help: pad widths ${pads} (want 5,2,7,6,)"
