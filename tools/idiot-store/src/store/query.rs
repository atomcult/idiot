//! Read-only store queries for `idiot store`: the account's stores and
//! snaps, a store's snaps (admins), a snap's channel map, and whether a
//! revision can be downloaded. Each returns plain records; the command
//! prints them as tab-separated lines for sh to format.
//!
//! Authorised calls send the header snapd builds (`credential::auth_header`)
//! and, when the store answers `macaroon-needs-refresh`, refresh the
//! discharge with Ubuntu SSO and retry once. The fresh discharge is used
//! for the rest of the run and kept in the saved credential file it came
//! from, when there is one (`credential::resolve`).

use super::{assertion, credential, error_message, USER_AGENT};
use crate::error::StoreError;
use crate::store::SendRetrying;
use reqwest::blocking::{Client, RequestBuilder};
use reqwest::redirect::Policy;
use reqwest::StatusCode;
use serde_json::{json, Value};

pub(crate) const DASHBOARD: &str = "https://dashboard.snapcraft.io";
pub(crate) const API: &str = "https://api.snapcraft.io";
pub(crate) const REFRESH_ENDPOINT: &str = "https://login.ubuntu.com/api/v2/tokens/refresh";
const INFO_FIELDS: &str = "download,revision,version,created-at,architectures,type,confinement";

/// A credential for a run of queries; refreshed in place when needed.
pub struct Auth {
    pub(crate) credential: String,
}

impl Auth {
    pub fn new(credential: &str) -> Self {
        Auth {
            credential: credential.trim().to_string(),
        }
    }
}

/// A response's status, body and whether it asks for a refresh; redirects
/// are never followed.
pub struct Reply {
    pub status: StatusCode,
    pub body: String,
    pub wants_refresh: bool,
}

impl Reply {
    pub(crate) fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or(Value::Null)
    }
}

pub(crate) fn client() -> Result<Client, StoreError> {
    Ok(Client::builder()
        .user_agent(USER_AGENT)
        .redirect(Policy::none())
        .build()?)
}

/// The error codes in a store error body (`error_list` or `error-list`).
pub(crate) fn error_codes(body: &Value) -> Vec<String> {
    ["error_list", "error-list"]
        .iter()
        .filter_map(|k| body.get(k).and_then(Value::as_array))
        .flatten()
        .filter_map(|e| e.get("code").and_then(Value::as_str).map(str::to_owned))
        .collect()
}

/// Whether the store wants the discharge refreshed: the dashboard says so
/// in the error body, downloads in `WWW-Authenticate` (as snapd reads it).
pub fn needs_refresh(body: &Value) -> bool {
    error_codes(body)
        .iter()
        .any(|c| c == "macaroon-needs-refresh")
}

fn header_wants_refresh(resp: &reqwest::blocking::Response) -> bool {
    resp.headers()
        .get(reqwest::header::WWW_AUTHENTICATE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("needs_refresh=1"))
}

/// A response read into a Reply. Only for answers whose body is small (API
/// responses and error bodies), never a snap.
pub(crate) fn reply(resp: reqwest::blocking::Response) -> Reply {
    let status = resp.status();
    let header = header_wants_refresh(&resp);
    let body = resp.text().unwrap_or_default();
    let wants_refresh = status == StatusCode::UNAUTHORIZED
        && (header || needs_refresh(&serde_json::from_str(&body).unwrap_or(Value::Null)));
    Reply {
        status,
        body,
        wants_refresh,
    }
}

/// Sends `build()` as is, or authorised with `auth`, refreshing the
/// discharge and retrying once when the store asks for it.
pub(crate) fn send(
    client: &Client,
    auth: Option<&mut Auth>,
    build: impl Fn() -> RequestBuilder,
) -> Result<Reply, StoreError> {
    let attempt = |cred: Option<&str>| -> Result<Reply, StoreError> {
        let mut rq = build();
        if let Some(c) = cred {
            rq = rq.header("Authorization", credential::auth_header(c)?);
        }
        Ok(reply(rq.send_retrying()?))
    };
    let Some(auth) = auth else {
        return attempt(None);
    };
    let first = attempt(Some(&auth.credential))?;
    if !first.wants_refresh {
        return Ok(first);
    }
    auth.credential = refresh(client, &auth.credential)?;
    attempt(Some(&auth.credential))
}

/// The credential with a fresh discharge from Ubuntu SSO.
pub(crate) fn refresh(client: &Client, cred: &str) -> Result<String, StoreError> {
    refresh_at(client, REFRESH_ENDPOINT, cred)
}

/// `refresh`, asking `endpoint` (a local server in tests).
pub(crate) fn refresh_at(
    client: &Client,
    endpoint: &str,
    cred: &str,
) -> Result<String, StoreError> {
    let (_, discharge) = credential::decode(cred)?;
    let resp = client
        .post(endpoint)
        .header("Accept", "application/json")
        .json(&json!({ "discharge_macaroon": discharge }))
        .send_retrying()?;
    let status = resp.status();
    let body: Value = resp.json().unwrap_or(Value::Null);
    if !status.is_success() {
        return Err(StoreError::Rejected);
    }
    let fresh = body
        .get("discharge_macaroon")
        .and_then(Value::as_str)
        .ok_or_else(|| StoreError::Store("no discharge in SSO's refresh answer".into()))?;
    let renewed = credential::with_discharge(cred, fresh)?;
    credential::keep_renewed(&renewed);
    Ok(renewed)
}

pub(crate) fn rejected_or(reply: &Reply) -> StoreError {
    match reply.status {
        StatusCode::UNAUTHORIZED => StoreError::Rejected,
        _ => StoreError::Store(format!(
            "{}: {}",
            reply.status,
            error_message(&reply.json())
        )),
    }
}

/// A store the account belongs to.
#[derive(Debug, PartialEq)]
pub struct StoreRole {
    pub id: String,
    pub name: String,
    pub roles: Vec<String>,
}

/// A snap the account publishes or collaborates on (default series).
#[derive(Debug, PartialEq)]
pub struct AccountSnap {
    pub name: String,
    pub store: String,
    pub private: bool,
    /// The publisher's username.
    pub publisher: String,
}

pub fn account(auth: &mut Auth) -> Result<(Vec<StoreRole>, Vec<AccountSnap>), StoreError> {
    let c = client()?;
    let reply = send(&c, Some(auth), || {
        c.get(format!("{DASHBOARD}/dev/api/account"))
            .header("Accept", "application/json")
    })?;
    if !reply.status.is_success() {
        return Err(rejected_or(&reply));
    }
    parse_account(&reply.json())
}

pub(crate) fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn text(v: &Value, k: &str) -> String {
    v.get(k)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

pub fn parse_account(json: &Value) -> Result<(Vec<StoreRole>, Vec<AccountSnap>), StoreError> {
    let stores = json
        .get("stores")
        .and_then(Value::as_array)
        .ok_or_else(|| StoreError::Store("unexpected account response".into()))?
        .iter()
        .map(|s| StoreRole {
            id: text(s, "id"),
            name: text(s, "name"),
            roles: strings(&s["roles"]),
        })
        .collect();
    let mut snaps: Vec<AccountSnap> = json["snaps"]["16"]
        .as_object()
        .map(|m| {
            m.iter()
                .map(|(name, info)| AccountSnap {
                    name: name.clone(),
                    store: text(info, "store"),
                    private: info["private"].as_bool().unwrap_or(false),
                    publisher: text(&info["publisher"], "username"),
                })
                .collect()
        })
        .unwrap_or_default();
    snaps.sort_by(|a, b| a.name.cmp(&b.name));
    Ok((stores, snaps))
}

/// A signing key registered to the account.
#[derive(Debug, PartialEq)]
pub struct AccountKey {
    pub sha3_384: String,
    pub name: String,
    /// When it was registered, when the reply says.
    pub since: String,
}

/// The account's ID and registered keys from a `/dev/api/account` reply
/// (`account-keys`, or `account_keys` as snapcraft also reads it).
pub fn parse_account_keys(json: &Value) -> Result<(String, Vec<AccountKey>), StoreError> {
    let id = text(json, "account_id");
    if id.is_empty() {
        return Err(StoreError::Store(
            "unexpected account response: no account_id".into(),
        ));
    }
    let keys = ["account-keys", "account_keys"]
        .iter()
        .find_map(|k| json.get(k).and_then(Value::as_array))
        .map(|a| {
            a.iter()
                .filter(|k| !text(k, "public-key-sha3-384").is_empty())
                .map(|k| AccountKey {
                    sha3_384: text(k, "public-key-sha3-384"),
                    name: text(k, "name"),
                    since: text(k, "since"),
                })
                .collect()
        })
        .unwrap_or_default();
    Ok((id, keys))
}

/// The account's ID and registered keys.
pub fn account_keys(auth: &mut Auth) -> Result<(String, Vec<AccountKey>), StoreError> {
    let c = client()?;
    let reply = send(&c, Some(auth), || {
        c.get(format!("{DASHBOARD}/dev/api/account"))
            .header("Accept", "application/json")
    })?;
    if !reply.status.is_success() {
        return Err(rejected_or(&reply));
    }
    parse_account_keys(&reply.json())
}

/// Whether `text` is one account-key-request assertion.
pub fn is_key_request(text: &str) -> bool {
    text.starts_with("type: account-key-request\n") && !text.contains("\n\ntype: ")
}

/// The body of a key registration, as snapcraft sends it.
pub fn register_body(request: &str) -> Value {
    json!({ "account_key_request": request })
}

/// Register the key in the account-key-request `request` (from `snap
/// export-key --account=<id> <name>`): Ok(Err(reason)) when the store
/// refuses it.
pub fn register_key(auth: &mut Auth, request: &str) -> Result<Result<(), String>, StoreError> {
    let c = client()?;
    let body = register_body(request);
    let reply = send(&c, Some(auth), || {
        c.post(format!("{DASHBOARD}/dev/api/account/account-key"))
            .header("Accept", "application/json")
            .json(&body)
    })?;
    parse_register(&reply)
}

pub fn parse_register(reply: &Reply) -> Result<Result<(), String>, StoreError> {
    match reply.status {
        s if s.is_success() => Ok(Ok(())),
        StatusCode::UNAUTHORIZED => Err(StoreError::Rejected),
        s if s.is_client_error() => Ok(Err(
            error_message(&reply.json()).replace(['\t', '\n', '\r'], " ")
        )),
        _ => Err(rejected_or(reply)),
    }
}

/// A snap in a brand store's list (store admins).
#[derive(Debug, PartialEq)]
pub struct StoreSnap {
    pub name: String,
    pub owner: String,
    pub private: bool,
    pub snap_id: String,
    /// `latest-release`: channel, revision and version, when there is one.
    pub latest: Option<(String, u64, String)>,
}

/// Why a store's snap list was refused.
#[derive(Debug, PartialEq)]
pub enum Refusal {
    /// The credential lacks this permission.
    Permission(String),
    /// Not an admin of the store, or no such store (the store can't say).
    NotAdmin,
}

pub fn store_snaps(
    auth: &mut Auth,
    store: &str,
) -> Result<Result<Vec<StoreSnap>, Refusal>, StoreError> {
    let c = client()?;
    let reply = send(&c, Some(auth), || {
        c.get(format!("{DASHBOARD}/api/v2/stores/{store}/snaps"))
            .header("Accept", "application/json")
    })?;
    parse_store_snaps(&reply)
}

/// How the store answered an admin-only store call: `Ok(None)` for a
/// success, a refusal for a missing permission or (404, other 403) no
/// rights, an error otherwise.
pub(crate) fn admin_refusal(reply: &Reply, json: &Value) -> Result<Option<Refusal>, StoreError> {
    match reply.status {
        s if s.is_success() => Ok(None),
        StatusCode::FORBIDDEN
            if error_codes(json)
                .iter()
                .any(|c| c == "macaroon-permission-required") =>
        {
            let perm = ["error-list", "error_list"]
                .iter()
                .filter_map(|k| json[k].as_array())
                .flatten()
                .find_map(|e| e["extra"]["permission"].as_str())
                .unwrap_or("store_admin");
            Ok(Some(Refusal::Permission(perm.to_string())))
        }
        StatusCode::NOT_FOUND | StatusCode::FORBIDDEN => Ok(Some(Refusal::NotAdmin)),
        _ => Err(rejected_or(reply)),
    }
}

pub fn parse_store_snaps(reply: &Reply) -> Result<Result<Vec<StoreSnap>, Refusal>, StoreError> {
    let json = reply.json();
    if let Some(r) = admin_refusal(reply, &json)? {
        return Ok(Err(r));
    }
    let mut snaps: Vec<StoreSnap> = json["snaps"]
        .as_array()
        .ok_or_else(|| StoreError::Store("unexpected store snaps response".into()))?
        .iter()
        .map(|s| StoreSnap {
            name: text(s, "name"),
            owner: s["users"]
                .as_array()
                .and_then(|u| {
                    u.iter()
                        .find(|u| strings(&u["roles"]).iter().any(|r| r == "owner"))
                        .or_else(|| u.first())
                })
                .map(|u| text(u, "username"))
                .unwrap_or_default(),
            private: s["private"].as_bool().unwrap_or(false),
            snap_id: text(s, "id"),
            latest: s["latest-release"].as_object().map(|l| {
                (
                    l.get("channel")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    l.get("revision").and_then(Value::as_u64).unwrap_or(0),
                    l.get("version")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                )
            }),
        })
        .collect();
    snaps.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Ok(snaps))
}

/// A member of a brand store (store admins). The account ID the store
/// sends is not kept: idiot has no use for it.
#[derive(Debug, PartialEq)]
pub struct StoreMember {
    pub username: String,
    pub roles: Vec<String>,
    pub displayname: String,
    pub email: String,
}

pub fn store_members(
    auth: &mut Auth,
    store: &str,
) -> Result<Result<Vec<StoreMember>, Refusal>, StoreError> {
    let c = client()?;
    let reply = send(&c, Some(auth), || {
        c.get(format!("{DASHBOARD}/api/v2/stores/{store}/users"))
            .header("Accept", "application/json")
    })?;
    parse_store_members(&reply)
}

pub fn parse_store_members(reply: &Reply) -> Result<Result<Vec<StoreMember>, Refusal>, StoreError> {
    let json = reply.json();
    if let Some(r) = admin_refusal(reply, &json)? {
        return Ok(Err(r));
    }
    let mut members: Vec<StoreMember> = json["users"]
        .as_array()
        .ok_or_else(|| StoreError::Store("unexpected store users response".into()))?
        .iter()
        .map(|u| StoreMember {
            username: text(u, "username"),
            roles: strings(&u["roles"]),
            displayname: text(u, "displayname"),
            email: text(u, "email"),
        })
        .collect();
    members.sort_by(|a, b| a.username.cmp(&b.username));
    Ok(Ok(members))
}

/// One channel and architecture in a snap's channel map.
#[derive(Debug, PartialEq, Clone)]
pub struct Channel {
    /// `track/risk`, or `track/risk/branch`.
    pub name: String,
    pub arch: String,
    pub revision: u64,
    pub version: String,
    pub released_at: String,
    pub url: String,
    /// The snap type: app, base, core, gadget, kernel, os, snapd
    /// (`fields=type`; empty when the reply has none).
    pub kind: String,
    /// The fields below are filled only when asked for (`channel-maps`).
    pub created_at: String,
    pub base: Option<String>,
    pub confinement: String,
    /// As snapd writes it: `0`, `1*`, else `read=0,1;write=1`.
    pub epoch: String,
    pub size: u64,
    pub sha3_384: String,
    /// The revision's components (`fields=resources`; empty otherwise).
    pub components: Vec<Component>,
}

/// A component released with a channel's snap revision (an info reply's
/// `resources`).
#[derive(Debug, PartialEq, Clone)]
pub struct Component {
    pub name: String,
    /// The type without `component/`, e.g. kernel-modules.
    pub kind: String,
    pub revision: u64,
    pub version: String,
    pub created_at: String,
    pub size: u64,
    pub sha3_384: String,
    pub url: String,
}

/// The components in a channel-map entry's `resources`.
pub fn parse_components(entry: &Value) -> Vec<Component> {
    entry["resources"]
        .as_array()
        .map(|rs| {
            rs.iter()
                .map(|r| {
                    let kind = text(r, "type");
                    Component {
                        name: text(r, "name"),
                        kind: kind.strip_prefix("component/").unwrap_or(&kind).to_string(),
                        revision: r["revision"].as_u64().unwrap_or(0),
                        version: text(r, "version"),
                        created_at: text(r, "created-at"),
                        size: r["download"]["size"].as_u64().unwrap_or(0),
                        sha3_384: text(&r["download"], "sha3-384"),
                        url: text(&r["download"], "url"),
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

/// An epoch object (`{"read": [..], "write": [..]}`) as snapd prints it:
/// `n` when both are `[n]`, `n*` when read is `[n-1, n]` and write `[n]`,
/// else `read=…;write=…`. Empty when absent.
pub fn epoch_string(e: &Value) -> String {
    if e.is_null() {
        return String::new();
    }
    let nums = |k: &str| -> Vec<u64> {
        e[k].as_array()
            .map(|a| a.iter().filter_map(Value::as_u64).collect())
            .unwrap_or_default()
    };
    let (r, w) = (nums("read"), nums("write"));
    match (r.as_slice(), w.as_slice()) {
        ([a], [b]) if a == b => a.to_string(),
        ([a, b], [c]) if a + 1 == *b && b == c => format!("{b}*"),
        _ => {
            let join = |v: &[u64]| v.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
            format!("read={};write={}", join(&r), join(&w))
        }
    }
}

/// A snap as the info call shows it: its name, ID and channel map.
#[derive(Debug, PartialEq, Clone)]
pub struct SnapInfo {
    pub name: String,
    pub id: String,
    pub channels: Vec<Channel>,
}

pub(crate) fn info_request(c: &Client, snap: &str, store: Option<&str>) -> RequestBuilder {
    info_request_with(c, snap, store, false)
}

/// The info request, asking for each revision's components too when
/// `components` is set.
pub(crate) fn info_request_with(
    c: &Client,
    snap: &str,
    store: Option<&str>,
    components: bool,
) -> RequestBuilder {
    let fields = if components {
        format!("{INFO_FIELDS},resources")
    } else {
        INFO_FIELDS.to_string()
    };
    let mut rq = c
        .get(format!("{API}/v2/snaps/info/{snap}"))
        .query(&[("fields", fields)])
        .header("Snap-Device-Series", "16")
        .header("Accept", "application/json");
    if let Some(id) = store {
        rq = rq.header("Snap-Device-Store", id);
    }
    rq
}

/// The snap (name, ID, channel map) as `auth` (or anyone, without) sees
/// it; None when the store doesn't show the snap.
pub fn info(
    auth: Option<&mut Auth>,
    snap: &str,
    store: Option<&str>,
) -> Result<Option<SnapInfo>, StoreError> {
    info_with(auth, snap, store, false)
}

/// `info`, with each revision's components when `components` is set.
pub fn info_with(
    auth: Option<&mut Auth>,
    snap: &str,
    store: Option<&str>,
    components: bool,
) -> Result<Option<SnapInfo>, StoreError> {
    info_on(&client()?, auth, snap, store, components)
}

/// `info_with` for each of `snaps` in turn, over one client (one
/// connection, no burst for the store to rate-limit), handing each answer
/// to `each` as it comes. A client that can't be built is every snap's
/// error.
pub fn info_each(
    mut auth: Option<&mut Auth>,
    snaps: &[String],
    store: Option<&str>,
    components: bool,
    mut each: impl FnMut(&str, Result<Option<SnapInfo>, StoreError>),
) {
    let c = match client() {
        Ok(c) => c,
        Err(e) => {
            let m = e.to_string();
            for s in snaps {
                each(s, Err(StoreError::Store(m.clone())));
            }
            return;
        }
    };
    for s in snaps {
        each(s, info_on(&c, auth.as_deref_mut(), s, store, components));
    }
}

fn info_on(
    c: &Client,
    auth: Option<&mut Auth>,
    snap: &str,
    store: Option<&str>,
    components: bool,
) -> Result<Option<SnapInfo>, StoreError> {
    let reply = send(c, auth, || info_request_with(c, snap, store, components))?;
    match reply.status {
        StatusCode::NOT_FOUND => Ok(None),
        s if s.is_success() => Ok(Some(snap_info(&reply.json()))),
        _ => Err(rejected_or(&reply)),
    }
}

/// The name, ID and channel map of an info reply.
pub fn snap_info(json: &Value) -> SnapInfo {
    SnapInfo {
        name: text(json, "name"),
        id: text(json, "snap-id"),
        channels: parse_info(json),
    }
}

pub fn parse_info(json: &Value) -> Vec<Channel> {
    let mut out: Vec<Channel> = json["channel-map"]
        .as_array()
        .map(|m| {
            m.iter()
                .map(|e| {
                    let ch = &e["channel"];
                    let mut name = format!("{}/{}", text(ch, "track"), text(ch, "risk"));
                    if let Some(b) = ch["branch"].as_str().filter(|b| !b.is_empty()) {
                        name = format!("{name}/{b}");
                    }
                    Channel {
                        name,
                        arch: text(ch, "architecture"),
                        revision: e["revision"].as_u64().unwrap_or(0),
                        version: text(e, "version"),
                        released_at: text(ch, "released-at"),
                        url: text(&e["download"], "url"),
                        created_at: text(e, "created-at"),
                        kind: text(e, "type"),
                        base: e["base"]
                            .as_str()
                            .filter(|b| !b.is_empty())
                            .map(str::to_owned),
                        confinement: text(e, "confinement"),
                        epoch: epoch_string(&e["epoch"]),
                        size: e["download"]["size"].as_u64().unwrap_or(0),
                        sha3_384: text(&e["download"], "sha3-384"),
                        components: parse_components(e),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort_by(|a, b| (&a.name, &a.arch).cmp(&(&b.name, &b.arch)));
    out
}

const RISKS: [&str; 4] = ["stable", "candidate", "beta", "edge"];

/// A channel as snapd reads it: a first segment that is a risk means the
/// `latest` track (`stable` -> `latest/stable`, `edge/fix` ->
/// `latest/edge/fix`), a track alone means its `stable` risk; `2.0/edge`
/// and `latest/edge/fix` as given.
pub fn normalise_channel(channel: &str) -> String {
    let first = channel.split('/').next().unwrap_or("");
    if RISKS.contains(&first) {
        format!("latest/{channel}")
    } else if !channel.contains('/') {
        format!("{channel}/stable")
    } else {
        channel.to_string()
    }
}

/// What a download attempt got: the status only (a redirect to the CDN is
/// the store allowing it). The body is never read.
pub fn download_status(auth: Option<&mut Auth>, url: &str) -> Result<StatusCode, StoreError> {
    let c = client()?;
    let attempt = |cred: Option<&str>| -> Result<reqwest::blocking::Response, StoreError> {
        let mut rq = c.get(url);
        if let Some(cr) = cred {
            rq = rq.header("Authorization", credential::auth_header(cr)?);
        }
        rq.send_retrying()
    };
    let Some(auth) = auth else {
        return Ok(attempt(None)?.status());
    };
    let resp = attempt(Some(&auth.credential))?;
    if resp.status() != StatusCode::UNAUTHORIZED {
        return Ok(resp.status());
    }
    // a 401's body is a short error, never the snap: safe to read
    if !reply(resp).wants_refresh {
        return Ok(StatusCode::UNAUTHORIZED);
    }
    auth.credential = refresh(&c, &auth.credential)?;
    Ok(attempt(Some(&auth.credential))?.status())
}

/// What `idiot store check` needs to know about one snap, revision and
/// download, as lines: `info anon|auth <status>`, then `release found
/// <channel> <arch> <revision>` or `release missing <channel> <arch>`, then
/// `download anon|auth <status>`. `auth` lines only with a credential.
///
/// With `component`, once the snap's download lines are in: `component
/// found <name> <revision> <version> <kind>` or `component missing
/// <name>`, `component-in <channel>` for each other channel with it for the
/// architecture, `components <name,…|->` (the snap's components anywhere),
/// then for a found one `component-download anon|auth <status>` and
/// `assertion snap-resource-revision|snap-resource-pair found|missing`.
pub fn probe(
    mut auth: Option<&mut Auth>,
    snap: &str,
    store: Option<&str>,
    channel: &str,
    arch: &str,
    component: Option<&str>,
) -> Result<Vec<String>, StoreError> {
    let c = client()?;
    let mut lines = Vec::new();
    let comps = component.is_some();
    let anon = send(&c, None, || info_request_with(&c, snap, store, comps))?;
    lines.push(format!("info\tanon\t{}", anon.status.as_u16()));
    let mut seen = anon;
    if let Some(a) = auth.as_deref_mut() {
        let authed = send(&c, Some(a), || info_request_with(&c, snap, store, comps))?;
        lines.push(format!("info\tauth\t{}", authed.status.as_u16()));
        if authed.status.is_success() {
            seen = authed;
        }
    }
    if !seen.status.is_success() {
        return Ok(lines);
    }
    let channel = normalise_channel(channel);
    let map = parse_info(&seen.json());
    let Some(entry) = map.iter().find(|e| e.name == channel && e.arch == arch) else {
        lines.push(format!("release\tmissing\t{channel}\t{arch}"));
        return Ok(lines);
    };
    lines.push(format!(
        "release\tfound\t{channel}\t{arch}\t{}",
        entry.revision
    ));
    lines.push(format!(
        "download\tanon\t{}",
        download_status(None, &entry.url)?.as_u16()
    ));
    if let Some(a) = auth.as_deref_mut() {
        lines.push(format!(
            "download\tauth\t{}",
            download_status(Some(a), &entry.url)?.as_u16()
        ));
    }
    let Some(name) = component else {
        return Ok(lines);
    };
    let (more, found) = component_lines(&map, entry, name);
    lines.extend(more);
    let Some(k) = found else {
        return Ok(lines);
    };
    lines.push(format!(
        "component-download\tanon\t{}",
        download_status(None, &k.url)?.as_u16()
    ));
    if let Some(a) = auth.as_deref_mut() {
        lines.push(format!(
            "component-download\tauth\t{}",
            download_status(Some(a), &k.url)?.as_u16()
        ));
    }
    let snap_id = text(&seen.json(), "snap-id");
    let mut fetcher = assertion::Fetcher::new(auth, store.map(str::to_owned), None)?;
    for (kind, path) in component_assertion_paths(&snap_id, &k, entry.revision) {
        let state = match assertion::Source::fetch(&mut fetcher, &path) {
            Ok(_) => "found",
            Err(StoreError::NotFound(_)) => "missing",
            Err(e) => return Err(e),
        };
        lines.push(format!("assertion\t{kind}\t{state}"));
    }
    Ok(lines)
}

/// The component lines for `name` in `entry` (a channel and architecture
/// of `map`), and the component when that revision has it.
pub fn component_lines(
    map: &[Channel],
    entry: &Channel,
    name: &str,
) -> (Vec<String>, Option<Component>) {
    let mut lines = Vec::new();
    let found = entry.components.iter().find(|k| k.name == name).cloned();
    match &found {
        Some(k) => lines.push(format!(
            "component\tfound\t{name}\t{}\t{}\t{}",
            k.revision,
            if k.version.is_empty() {
                "-"
            } else {
                &k.version
            },
            if k.kind.is_empty() { "-" } else { &k.kind }
        )),
        None => lines.push(format!("component\tmissing\t{name}")),
    }
    for c in map {
        if c.arch == entry.arch
            && c.name != entry.name
            && c.components.iter().any(|k| k.name == name)
        {
            lines.push(format!("component-in\t{}", c.name));
        }
    }
    let mut all: Vec<&str> = map
        .iter()
        .flat_map(|c| c.components.iter().map(|k| k.name.as_str()))
        .collect();
    all.sort_unstable();
    all.dedup();
    lines.push(format!(
        "components\t{}",
        if all.is_empty() {
            "-".to_string()
        } else {
            all.join(",")
        }
    ));
    (lines, found)
}

/// The two assertions snapd fetches before installing component `k` of
/// snap `snap_id` at snap revision `snap_rev`: (type, path under
/// `/v2/assertions/`).
pub fn component_assertion_paths(
    snap_id: &str,
    k: &Component,
    snap_rev: u64,
) -> [(&'static str, String); 2] {
    [
        (
            "snap-resource-revision",
            format!(
                "snap-resource-revision/{snap_id}/{}/{}",
                k.name,
                assertion::sha3_key(&k.sha3_384)
            ),
        ),
        (
            "snap-resource-pair",
            format!(
                "snap-resource-pair/{snap_id}/{}/{}/{snap_rev}",
                k.name, k.revision
            ),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> Value {
        let path = format!("{}/src/testdata/store/{name}", env!("CARGO_MANIFEST_DIR"));
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    fn fake(status: u16, name: &str) -> Reply {
        Reply {
            status: StatusCode::from_u16(status).unwrap(),
            body: fixture(name).to_string(),
            wants_refresh: false,
        }
    }

    #[test]
    fn component_probe_lines() {
        let map = parse_info(&fixture("info-components.json"));
        let at = |n: &str, a: &str| map.iter().find(|c| c.name == n && c.arch == a).unwrap();
        let (lines, found) = component_lines(&map, at("26.04/stable", "amd64"), "nouveau-ko");
        let k = found.unwrap();
        assert_eq!(
            lines[0],
            format!(
                "component\tfound\tnouveau-ko\t{}\t-\tkernel-modules",
                k.revision
            )
        );
        assert!(lines.contains(&"component-in\t26.10/edge".to_string()));
        assert!(!lines.iter().any(|l| l.contains("26.04/stable\n")));
        assert!(lines.last().unwrap().starts_with("components\tnouveau-ko,"));
        let (lines, found) = component_lines(&map, at("latest/stable", "amd64"), "nouveau-ko");
        assert!(found.is_none());
        assert_eq!(lines[0], "component\tmissing\tnouveau-ko");
        assert!(lines.contains(&"component-in\t26.04/stable".to_string()));
    }

    #[test]
    fn component_assertion_keys() {
        let k = Component {
            name: "vm".into(),
            kind: "standard".into(),
            revision: 9,
            version: String::new(),
            created_at: String::new(),
            size: 1,
            sha3_384: "00".repeat(47) + "ff",
            url: String::new(),
        };
        let [(t1, p1), (t2, p2)] = component_assertion_paths("SNAPID", &k, 12);
        assert_eq!(t1, "snap-resource-revision");
        // 47 zero bytes then 0xff, base64url without padding (64 characters)
        assert_eq!(
            p1,
            format!("snap-resource-revision/SNAPID/vm/{}D_", "A".repeat(62))
        );
        assert_eq!(t2, "snap-resource-pair");
        assert_eq!(p2, "snap-resource-pair/SNAPID/vm/9/12");
    }

    #[test]
    fn components_per_channel() {
        let map = parse_info(&fixture("info-components.json"));
        let at = |n: &str, a: &str| map.iter().find(|c| c.name == n && c.arch == a).unwrap();
        let s64 = at("26.04/stable", "amd64");
        assert_eq!(s64.components.len(), 3);
        let k = &s64.components[0];
        assert_eq!(k.name, "nouveau-ko");
        assert_eq!(k.kind, "kernel-modules");
        assert!(k.revision > 0 && k.size > 0 && k.sha3_384.len() == 96);
        assert!(k.url.starts_with("https://api.snapcraft.io/"));
        assert_eq!(k.version, "");
        assert_eq!(at("26.04/stable", "arm64").components.len(), 3);
        assert!(at("latest/stable", "amd64").components.is_empty());
    }

    #[test]
    fn account_keys_with_and_without_since() {
        let (id, keys) = parse_account_keys(&fixture("account-keys.json")).unwrap();
        assert_eq!(id, "AccountIdPlaceholderXXXXXXXXXXXX");
        assert_eq!(keys.len(), 2);
        assert_eq!(keys[0].name, "brand-key");
        assert_eq!(keys[0].since, "2025-06-01T10:00:00Z");
        assert_eq!(keys[1].since, "");
        // the other spelling snapcraft reads, and the live reply's empty list
        let other =
            json!({"account_id": "x", "account_keys": [{"name": "k", "public-key-sha3-384": "s"}]});
        assert_eq!(parse_account_keys(&other).unwrap().1.len(), 1);
        assert!(parse_account_keys(&fixture("account.json"))
            .unwrap()
            .1
            .is_empty());
        assert!(parse_account_keys(&json!({})).is_err());
    }

    #[test]
    fn key_registration() {
        let req = "type: account-key-request\naccount-id: x\nname: k\n\nSIG\n";
        assert!(is_key_request(req));
        assert!(!is_key_request("type: account-key\n"));
        assert!(!is_key_request(""));
        assert_eq!(register_body(req), json!({"account_key_request": req}));
        let r = |status: u16, body: &str| Reply {
            status: StatusCode::from_u16(status).unwrap(),
            body: body.into(),
            wants_refresh: false,
        };
        assert_eq!(parse_register(&r(200, "{}")).unwrap(), Ok(()));
        assert_eq!(
            parse_register(&r(
                409,
                r#"{"error-list": [{"code": "x", "message": "key already registered"}]}"#
            ))
            .unwrap(),
            Err("key already registered".into())
        );
        assert_eq!(parse_register(&r(401, "{}")).unwrap_err().exit_code(), 2);
        assert_eq!(parse_register(&r(500, "{}")).unwrap_err().exit_code(), 3);
    }

    #[test]
    fn account_stores_and_snaps() {
        let (stores, snaps) = parse_account(&fixture("account.json")).unwrap();
        assert_eq!(stores.len(), 3);
        assert_eq!(stores[1].id, "abc123StoreIdXXXXXXX");
        assert_eq!(stores[1].name, "Example Team Store");
        assert_eq!(stores[1].roles, ["admin", "access", "review", "view"]);
        assert_eq!(
            snaps,
            [
                AccountSnap {
                    name: "hello-global".into(),
                    store: "Global".into(),
                    private: false,
                    publisher: "someone".into()
                },
                AccountSnap {
                    name: "hello-team".into(),
                    store: "Example Team Store".into(),
                    private: true,
                    publisher: "test-user".into()
                },
            ]
        );
    }

    #[test]
    fn store_snaps_listed() {
        let snaps = parse_store_snaps(&fake(200, "store-snaps.json"))
            .unwrap()
            .unwrap();
        assert_eq!(
            snaps[0],
            StoreSnap {
                name: "core".into(),
                owner: "publisher".into(),
                private: false,
                snap_id: "SnapIdCoreXXXXXXXXXXXXXXXXXXXXXX".into(),
                latest: Some(("stable".into(), 1, "1".into())),
            }
        );
        assert_eq!(
            snaps[1],
            StoreSnap {
                name: "hello-team".into(),
                owner: "test-user".into(),
                private: true,
                snap_id: "SnapIdHelloTeamXXXXXXXXXXXXXXXXX".into(),
                latest: Some(("stable".into(), 3, "0.3".into())),
            }
        );
    }

    #[test]
    fn store_snaps_refusals() {
        assert_eq!(
            parse_store_snaps(&fake(403, "store-snaps-403.json")).unwrap(),
            Err(Refusal::Permission("store_admin".into()))
        );
        let not_found = Reply {
            status: StatusCode::NOT_FOUND,
            body: "{}".into(),
            wants_refresh: false,
        };
        assert_eq!(
            parse_store_snaps(&not_found).unwrap(),
            Err(Refusal::NotAdmin)
        );
    }

    #[test]
    fn store_members_listed() {
        let members = parse_store_members(&fake(200, "store-members.json"))
            .unwrap()
            .unwrap();
        let names: Vec<&str> = members.iter().map(|m| m.username.as_str()).collect();
        assert_eq!(names, ["alice-example", "bob-example", "carol-example"]);
        assert_eq!(
            members[0],
            StoreMember {
                username: "alice-example".into(),
                roles: vec!["admin".into(), "review".into(), "view".into()],
                displayname: "Alice Example".into(),
                email: "alice@example.com".into(),
            }
        );
    }

    #[test]
    fn store_members_refusals() {
        assert_eq!(
            parse_store_members(&fake(403, "store-snaps-403.json")).unwrap(),
            Err(Refusal::Permission("store_admin".into()))
        );
        let not_found = Reply {
            status: StatusCode::NOT_FOUND,
            body: "{}".into(),
            wants_refresh: false,
        };
        assert_eq!(
            parse_store_members(&not_found).unwrap(),
            Err(Refusal::NotAdmin)
        );
    }

    #[test]
    fn info_channel_map() {
        let map = parse_info(&fixture("info.json"));
        assert_eq!(map.len(), 2);
        assert_eq!(map[0].name, "latest/edge");
        assert_eq!(map[0].arch, "arm64");
        assert_eq!(map[0].revision, 4);
        assert_eq!(map[1].name, "latest/stable");
        assert!(map[1].url.ends_with("_3.snap"));
        let map = parse_info(&fixture("info-hello-world.json"));
        let e = map
            .iter()
            .find(|e| e.name == "latest/stable" && e.arch == "amd64")
            .unwrap();
        assert_eq!(e.revision, 29);
        assert_eq!(e.size, 20480);
        assert!(e.sha3_384.starts_with("b07bdb78e762c2e6"));
        assert_eq!(
            text(&fixture("info-hello-world.json"), "snap-id"),
            "buPKUD3TKqCOgLEjjHx5kSiCpIs5cMuQ"
        );
    }

    #[test]
    fn info_id_and_types() {
        // a real anonymous reply for a public snap (README.md)
        let info = snap_info(&fixture("info-pc-kernel.json"));
        assert_eq!(info.name, "pc-kernel");
        assert_eq!(info.id, "pYVQrBcKmBa0mZ4CCN7ExT6jH8rY1hza");
        assert_eq!(info.channels.len(), 8);
        assert!(info.channels.iter().all(|c| c.kind == "kernel"));
        let stable: Vec<_> = info
            .channels
            .iter()
            .filter(|c| c.name == "24/stable")
            .map(|c| (c.arch.as_str(), c.revision))
            .collect();
        assert_eq!(stable, [("amd64", 3908), ("arm64", 3909)]);
        // a reply without types (an older fixture) leaves the field empty
        assert!(parse_info(&fixture("info.json"))
            .iter()
            .all(|c| c.kind.is_empty()));
    }

    #[test]
    fn refresh_trigger() {
        assert!(needs_refresh(&fixture("needs-refresh.json")));
        assert!(!needs_refresh(&fixture("store-snaps-403.json")));
        assert!(!needs_refresh(&Value::Null));
    }

    /// A one-request HTTP server answering 302: the probe must report the
    /// redirect, not follow it.
    #[test]
    fn download_does_not_follow_redirects() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let _ = s.read(&mut buf);
            s.write_all(
                b"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:9/never\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            )
            .unwrap();
        });
        let status = download_status(None, &format!("http://127.0.0.1:{port}/x.snap")).unwrap();
        assert_eq!(status, StatusCode::FOUND);
        server.join().unwrap();
    }

    /// A download 401 asking for a refresh in WWW-Authenticate (as the store
    /// sends it) is recognised.
    #[test]
    fn refresh_from_header() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let _ = s.read(&mut buf);
            s.write_all(b"HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Macaroon needs_refresh=1\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
        });
        let resp = client()
            .unwrap()
            .get(format!("http://127.0.0.1:{port}/x"))
            .send()
            .unwrap();
        assert!(reply(resp).wants_refresh);
        server.join().unwrap();
    }

    #[test]
    fn channels_normalised() {
        assert_eq!(normalise_channel("stable"), "latest/stable");
        assert_eq!(normalise_channel("2.0/edge"), "2.0/edge");
        assert_eq!(normalise_channel("latest/edge/fix"), "latest/edge/fix");
        assert_eq!(normalise_channel("edge/fix"), "latest/edge/fix");
        assert_eq!(normalise_channel("beta"), "latest/beta");
        assert_eq!(normalise_channel("2.0"), "2.0/stable");
    }
}
