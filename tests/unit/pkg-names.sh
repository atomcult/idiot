# shellcheck shell=sh
# tests/unit/pkg-names.sh - idiot pkg's index names are names, not paths
#
# share/pkg.sh's pkg_name_ok and pkg_deb_name_ok: the package and .deb
# names an index gives become directories and files under idiot pkg's
# stage, state and download cache, so anything that could be a path (or
# an option) is refused. No snap, no network.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"
IDIOT_ROOT="${ROOT}"
# shellcheck source=share/common.sh
. "${ROOT}/share/common.sh"
include pkg.sh

bad=''
for n in ripgrep libgit2-1.9 g++ libstdc++6 python3.13 0ad; do
    pkg_name_ok "${n}" || bad="${bad} ${n}"
done
for n in '' .. ../x -x Foo 'a b' 'a/b' "$(printf 'a\nb')"; do
    ! pkg_name_ok "${n}" || bad="${bad} '${n}'"
done
[ -z "${bad}" ] &&
    ok "pkg names: Debian package names pass, paths and options don't" ||
    fail "pkg names: wrong for:${bad}"

bad=''
for n in ripgrep_14.1.1-1_amd64.deb 'vim_2%3a9.1.0-1ubuntu1_amd64.deb' g++-14_14.2.0-4~ubuntu1_amd64.deb hello-tool_1.0_all.deb; do
    pkg_deb_name_ok "${n}" || bad="${bad} ${n}"
done
for n in '' .deb ..deb .x.deb x.tar ../x.deb 'a b.deb' "$(printf 'a\n.deb')"; do
    ! pkg_deb_name_ok "${n}" || bad="${bad} '${n}'"
done
[ -z "${bad}" ] &&
    ok "pkg names: archive .deb names pass, paths and others don't" ||
    fail "pkg names: .deb wrong for:${bad}"

# an unpacked package is looked over before anything follows its paths
t="$(mktemp -d)"
mkdir -p "${t}/fine/usr/share/doc" "${t}/fine/usr/bin" "${t}/host/share/man" \
    "${t}/link-usr" "${t}/link-share/usr" "${t}/nl/a
host"
ln -s ../host "${t}/link-usr/usr"
ln -s ../../host/share "${t}/link-share/usr/share"
: >"${t}/nl/a
host/x"
bad=''
[ -z "$(pkg_unpacked_why "${t}/fine")" ] || bad="${bad} fine"
[ "$(pkg_unpacked_why "${t}/nl")" = 'a\nhost: a newline in a file name' ] || bad="${bad} nl-message"
for d in link-usr link-share nl; do
    [ -n "$(pkg_unpacked_why "${t}/${d}")" ] || bad="${bad} ${d}"
done
[ -z "${bad}" ] &&
    ok "pkg unpack: usr or usr/share as a link, and a newline in a name, are refused" ||
    fail "pkg unpack: wrong for:${bad}"
rm -rf "${t:?}"

bad=''
for n in main universe non-free-firmware contrib; do
    pkg_comp_ok "${n}" || bad="${bad} ${n}"
done
for n in '' .. ../x -x 'a/b' '*' .hidden; do
    ! pkg_comp_ok "${n}" || bad="${bad} '${n}'"
done
[ -z "${bad}" ] &&
    ok "pkg components: component names pass, paths, options and globs don't" ||
    fail "pkg components: wrong for:${bad}"
