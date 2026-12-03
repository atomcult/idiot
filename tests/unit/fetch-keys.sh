# shellcheck shell=sh
# tests/unit/fetch-keys.sh - assertion fetch's names, resolved offline
#
# share/assertcache.sh's resolvers with saved credentials and their
# cached account status in throwaway directories, a saved store with a
# recorded brand, and a stub snap on PATH for snap keys. No store, no
# network: every name resolves from idiot's state or not at all.

# shellcheck disable=SC2015 # ok and fail always succeed: A && ok || fail is safe
# shellcheck source=tests/unit/lib
. "${UNIT:?}/lib"
IDIOT_ROOT="${ROOT}"
# shellcheck source=share/common.sh
. "${ROOT}/share/common.sh"
include creds.sh
include stores.sh
include assertcache.sh

IDIOT_AUTH_DIR="${TMPDIR:?}/fk-auth"
IDIOT_STORES_DIR="${TMPDIR}/fk-stores"
w="${IDIOT_CACHE_DIR:?}/whoami"
bin="${TMPDIR}/fk-bin"
mkdir -p "${IDIOT_AUTH_DIR}" "${IDIOT_STORES_DIR}" "${w}" "${bin}"
for c in work admin ci; do printf 'cred\n' >"${IDIOT_AUTH_DIR}/${c}"; done
printf 'id: workAcct\nusername: lauren-brock\n' >"${w}/work"
printf 'id: workAcct\nusername: lauren-brock\n' >"${w}/admin"
printf 'id: ciAcct\nusername: ci-bot\n' >"${w}/ci"
printf 'IoTstore1\n' >"${IDIOT_STORES_DIR}/iot"
assertcache_set_store_brand IoTstore1 brandAcct
cat >"${bin}/snap" <<'STUB'
#!/bin/sh
[ "${1}" = keys ] && printf 'Name       SHA3-384\nbrand-key  localSha\n'
STUB
chmod +x "${bin}/snap"
PATH="${bin}:${PATH}"

b() { assertcache_brand "${1}" 2>/dev/null; }
[ "$(b work)" = workAcct ] && [ "$(b ci-bot)" = ciAcct ] && [ "$(b lauren-brock)" = workAcct ] &&
    [ "$(b iot)" = brandAcct ] && [ "$(b canonical)" = canonical ] &&
    ok "fetch keys: brands by login, username and store; anything else as given" ||
    fail "fetch keys: brands: $(b work) $(b ci-bot) $(b lauren-brock) $(b iot) $(b canonical)"

# a name two different accounts answer to
printf 'id: otherAcct\nusername: iot\n' >"${w}/ci"
why="$(assertcache_brand iot)"
rc=$?
[ "${rc}" -ne 0 ] && case "${why}" in *brandAcct*otherAcct* | *otherAcct*brandAcct*) true ;; *) false ;; esac &&
    ok "fetch keys: a name for two accounts fails, listing both" ||
    fail "fetch keys: ambiguous: rc ${rc}, '${why}'"

k() { assertcache_key "${1}" 2>/dev/null; }
long="hQclOJhYd6oEba5VVOx2VJ3dvoKk9tjNa4hZ0ra-ki34AwgXlgZ4l6k0w3nSOEin"
printf 'serial-key\tbrandSha\n' | assertcache_set brand/brandAcct signing-keys
[ "$(k brand-key)" = localSha ] && [ "$(k "${long}")" = "${long}" ] &&
    [ "$(UBUNTU_STORE_ID=IoTstore1 k serial-key)" = brandSha ] && [ -z "$(k serial-key)" ] &&
    ! k nope >/dev/null &&
    ok "fetch keys: keys by local name, by the store brand's listed name, or a SHA3-384" ||
    fail "fetch keys: keys: $(k brand-key) $(UBUNTU_STORE_ID=IoTstore1 k serial-key)"

# the cache: replace, add, refuse an unsafe ID, never fail
printf 'b\na\n' | assertcache_set brand/brandAcct models
assertcache_add brand/brandAcct models c
[ "$(assertcache_get brand/brandAcct models | paste -sd ' ' -)" = "a b c" ] &&
    printf 'x\n' | assertcache_set 'brand/../evil' models && [ ! -e "${IDIOT_CACHE_DIR}/complete/evil" ] &&
    ok "fetch keys: the cache replaces and adds, and refuses an unsafe ID" ||
    fail "fetch keys: cache: $(assertcache_get brand/brandAcct models | paste -sd ' ' -)"

chmod 500 "${IDIOT_CACHE_DIR}/complete/brand/brandAcct"
printf 'z\n' | assertcache_set brand/brandAcct models
rc=$?
chmod 700 "${IDIOT_CACHE_DIR}/complete/brand/brandAcct"
[ "${rc}" -eq 0 ] &&
    ok "fetch keys: a cache that can't be written changes nothing" ||
    fail "fetch keys: read-only cache: rc ${rc}"
