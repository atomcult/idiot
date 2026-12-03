# shellcheck shell=sh
# tests/unit/help.sh - every command's help follows STYLE.md's help rules
#
# Walks cmd/ (and vm's and example's own subcommands) from the source tree
# and checks each --help on stderr: Usage first; a description before the
# first section (a group may start with Subcommands); option rows only
# under Options: or Filters:; Environment and Examples after Options and
# Subcommands, with no prose after them; a group's usage ends
# <subcommand> [args...]. A group's subcommands: eight or fewer under
# Subcommands:, more in labelled blocks, each listed once.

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
    for _s in boot list stop reset delete snapshot install ack remodel validate control logs ssh console scp vars tpm \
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

# the main help: run and pkg alone under Tools & packages, right after
# VM & device; clean under Setup & upkeep
main="$(NO_COLOR=1 idiot 2>&1 </dev/null)"
# _under <heading>: the commands listed under it, space-separated
_under() {
    printf '%s\n' "${main}" | awk -v h="${1}" '$0 == h {on = 1; next} on && /^$/ {exit} on {print $1}' | tr '\n' ' '
}
before="$(printf '%s\n' "${main}" | grep -B4 '^Tools & packages:$' | grep -E '^[A-Z].*:$' | head -n 1)"
[ "$(_under 'Tools & packages:')" = "run pkg " ] && [ "${before}" = "VM & device:" ] &&
    case " $(_under 'Setup & upkeep:')" in *" clean "*) true ;; *) false ;; esac &&
    ok "help: run and pkg under Tools & packages, after VM & device; clean under Setup & upkeep" ||
    fail "help: tools '$(_under 'Tools & packages:')', before '${before}', setup '$(_under 'Setup & upkeep:')'"

# _group_problem: on a group page (stdin), what breaks the rule for its
# subcommand rows, or nothing: eight or fewer under Subcommands:, more in
# labelled blocks (no Subcommands:, none over eight), each listed once
_group_problem() {
    awk '
    /^[A-Z][A-Za-z ]*:$/ {
        h = $0; sub(/:$/, "", h)
        if (h == "Options" || h == "Environment" || h == "Examples" || h == "Example") h = ""
        else if (h != "Usage") heads[h] = 1
        next
    }
    # rows after a blank line still belong to the last heading; prose ends it
    /^$/ { next }
    /^[^ ]/ { h = ""; next }
    h != "" && h != "Usage" && /^  [a-z][a-z-]*  / {
        n = $1; total++; per[h]++
        if (seen[n]++) dup = dup " " n
    }
    END {
        if (dup != "") { print "listed twice:" dup; exit }
        if (total > 8 && ("Subcommands" in heads)) { print total " subcommands under Subcommands: (label the blocks)"; exit }
        for (k in per) if (per[k] > 8) { print per[k] " subcommands under " k ": (more than eight)"; exit }
    }
    '
}

for g in $(cd "${ROOT}/cmd" && find . -mindepth 1 -maxdepth 1 -type d | sed 's|^\./||' | sort) vm; do
    out="$(NO_COLOR=1 idiot "${g}" --help 2>&1 >/dev/null </dev/null)"
    why="$(printf '%s\n' "${out}" | _group_problem)"
    [ -z "${why}" ] && ok "help: idiot ${g}'s subcommands" || fail "help: idiot ${g}: ${why}"
done

# vm's group help has no boot options; vm boot's has them and no subcommands
vm="$(NO_COLOR=1 idiot vm --help 2>&1 </dev/null)"
boot="$(NO_COLOR=1 idiot vm boot --help 2>&1 </dev/null)"
! printf '%s\n' "${vm}" | grep -q '^  --memory' && ! printf '%s\n' "${vm}" | grep -q 'idiot vm boot --help' &&
    ! printf '%s\n' "${vm}" | grep -q 'shorter' &&
    ok "help: vm lists its subcommands, with no boot options, pointer or shortcut" ||
    fail "help: vm --help has boot's options, a pointer to vm boot --help, or a shortcut"
# vm has no boot shortcut: a word that isn't a subcommand fails, --help or not
: >"${TMPDIR:?}/core.img"
for w in "foo --help" "${TMPDIR}/core.img" "--tpm"; do
    # shellcheck disable=SC2086 # the words split on purpose
    out="$(IDIOT_EVAL_FILE="${TMPDIR}/ef" IDIOT_SHELL=bash idiot vm ${w} 2>&1 </dev/null)"
    rc=$?
    [ "${rc}" -ne 0 ] && printf '%s' "${out}" | grep -q 'unknown subcommand' &&
        ! printf '%s' "${out}" | grep -q '^Options:' &&
        ok "help: vm ${w##*/} fails as an unknown subcommand" ||
        fail "help: vm ${w##*/}: rc ${rc}: $(printf '%s' "${out}" | head -n 2)"
done
printf '%s\n' "${boot}" | awk '/^Options:$/ {o = 1} o && /^  --memory / {f = 1} END {exit !f}' &&
    ! printf '%s\n' "${boot}" | grep -q '^  install  ' &&
    ok "help: vm boot has its options and no subcommands" ||
    fail "help: vm boot --help: options missing or subcommands listed"
