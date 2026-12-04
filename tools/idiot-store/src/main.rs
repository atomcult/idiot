//! idiot-store - the Snap Store calls idiot can't make from sh.
//!
//! A leaf tool for idiot's `auth` commands: it only talks to the store.
//! Credentials never go through argv (visible in ps) or stdout: `login`
//! writes a private file, `whoami` reads the environment or a file.
//! `login` asks in an inline card on a terminal that can hold one (see
//! `cmd::login::card`), else with line prompts; `login --check-card` says
//! which (exit 0: the card).
//! `expiry` reads a credential's expiry caveats offline and prints only
//! those timestamps; `repair` strips base64 padding snapd can't read from a
//! credential file, in place, and prints only `ok`, `repaired` or `padded`.
//! `find` searches the store and `tracks` lists a snap's tracks (the
//! dashboard's, else the public channel map's).
//! `keys` lists the account's registered signing keys and `register-key`
//! registers one from an account-key-request on stdin.
//! `permissions`, `account`, `store-snaps`, `store-members`, `info`,
//! `channel-maps`, `releases`, `probe` and `metrics` are the
//! read-only queries behind `idiot store`, printing tab-separated lines.
//! `info --into <dir> <snap>...` looks several snaps up in turn over one
//! connection, writing each answer to `<dir>/info.<snap>` (or
//! `info.<snap>.none`, `info.<snap>.fail` with the error) instead.
//! `published` lists the validation sets or confdb schemas the account has
//! published; `publish` sends a signed one (read on stdin) to the store.
//! `assertion` fetches an assertion (and with `--chain` its prerequisites)
//! and prints the stream, only once every assertion has been fetched.
//! `download` fetches a released revision for an architecture into a
//! directory, verified against the store's size and sha3-384, with its
//! assertions beside it (`<name>_<rev>.assert`); the credential goes to the
//! store only, never to the CDN it redirects to. It prints one result
//! line: `snap <path> <name> <revision> <version> downloaded|cached`,
//! `unknown`, `unreleased <channel> <arch>` with `available <channel>
//! <revision>` lines, or `refused <status>`; a digest mismatch is exit 3.
//!
//! Exit status: 0 ok, 1 usage or local error, 2 authentication failed or
//! credential rejected, 3 network or store error, 4 not found (or hidden
//! from this credential: `assertion`, `info`, `tracks` and `metrics`).

use clap::{Args, Parser, Subcommand};
use std::process::ExitCode;

mod cmd;
#[path = "../../version.rs"]
mod version;

/// Permissions `snapcraft export-login` asks for by default.
const DEFAULT_PERMISSIONS: &str = "package_access,package_manage,package_metrics,package_push,package_register,package_release,package_update";

#[derive(Parser)]
#[command(
    name = "idiot-store",
    // -V/--version is handled before parsing (version::line)
    about = "Snap Store login and whoami for idiot"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Log in on the terminal and write a new credential to a private file
    Login(LoginArgs),
    /// A brand's Model Service models (`<name> <series>`) or signing keys
    /// (`<name> <sha3-384>`), with a token from login --gateway-token. Exit
    /// 2: the token was refused; 4: no Model Service for this brand
    ModelService(ModelServiceArgs),
    /// Show the account behind a credential, as `snapcraft whoami` does
    Whoami(WhoamiArgs),
    /// Print a credential's expiry caveats (offline): `root|discharge <time>`
    Expiry(ExpiryArgs),
    /// Strip base64 padding (which snapd can't read) from a credential file, in
    /// place (offline): prints ok, repaired, or with --check padded
    Repair(RepairArgs),
    /// A credential's permissions (offline), one per line
    Permissions(CredArgs),
    /// The account's stores (`store <id> <name> <roles>`) and snaps
    /// (`snap <name> <store name> <private|public> <publisher>`)
    Account(CredArgs),
    /// The account's ID and registered signing keys: `account <id>`, then
    /// `key <sha3-384> <name> <since|->` lines
    Keys(CredArgs),
    /// Register the account-key-request read on stdin (from `snap
    /// export-key --account=<id> <name>`): prints `registered` or `refused
    /// <reason>`; never echoes the request
    RegisterKey(CredArgs),
    /// A brand store's snaps (store admins with store_admin): `snap <name>
    /// <owner> <private|public> <snap-id> <latest channel|-> <latest
    /// revision|-> <latest version|->`, or `refused ...`
    StoreSnaps(StoreSnapsArgs),
    /// A brand store's members (store admins with store_admin):
    /// `member <username> <roles> <display name> <email>`, or `refused ...`
    StoreMembers(StoreSnapsArgs),
    /// A snap: `snap <name> <snap-id>`, then its channel map:
    /// `channel <track/risk> <arch> <revision> <version> <released-at> <type>`
    Info(InfoArgs),
    /// Several snaps' channel maps, in argument order: `snap <name> <snap-id>
    /// <publisher> <private|public> <title>`, `channel <name> <channel>
    /// <arch> <revision> <version> <released-at> <created-at> <type>
    /// <base|-> <confinement> <epoch> <size> <sha3-384>`, `component <name>
    /// <channel> <arch> <snap revision> <component> <kind> <revision>
    /// <version> <created-at> <size> <sha3-384>`, or `hidden <name>`
    ChannelMaps(ChannelMapsArgs),
    /// A snap's revisions and release history (publishers and
    /// collaborators, package_access): `revision ...` and `release ...`
    /// lines, or `refused permission <p>|not-collaborator|no-credential`
    Releases(ReleasesArgs),
    /// Whether a snap revision can be downloaded, anonymously and with the
    /// credential (statuses only; nothing is downloaded)
    Probe(ProbeArgs),
    /// One store metric of a snap (publishers and collaborators,
    /// package_metrics): `status <OK|NO DATA|FAIL>`, `date <d1> … <dn>`,
    /// `series <name> <released 1|0|-> <v1> … <vn>` (- for no value), or
    /// `refused permission <p>|not-collaborator`; --json the metric object
    Metrics(MetricsArgs),
    /// The account's published validation sets or confdb schemas:
    /// `validation-set <account> <name> <sequence> <revision> <timestamp>
    /// <snaps>`, `confdb-schema <account> <name> <revision> <timestamp>
    /// <views>`, or `refused permission <p>|other <message>`; --json the
    /// headers
    Published(PublishedArgs),
    /// Publish the signed validation set or confdb schema on stdin:
    /// `published <type> <account> <name> <sequence|-> <revision>`, or
    /// `refused permission <p>|other <message>`
    Publish(PublishArgs),
    /// Search the store as the active store shows it: `result <name>
    /// <snap-id> <publisher> <verified|-> <version> <channel> <summary>`
    Find(FindArgs),
    /// A snap's tracks: `source dashboard|public [<why>]`, then `track
    /// <name> <status|-> <created|-> <version-pattern|-> <default|->`
    Tracks(InfoArgs),
    /// Fetch an assertion by type and primary-key headers (header=value;
    /// snap-name= resolves snap-id, with snap-revision= a revision's
    /// sha3-384) and print the stream; --chain adds its prerequisites
    Assertion(AssertionArgs),
    /// Download a released revision for an architecture, verified, with its
    /// assertions: `snap <path> <name> <rev> <version> downloaded|cached`
    Download(DownloadArgs),
}

#[derive(Args)]
pub struct DownloadArgs {
    #[command(flatten)]
    cred: CredArgs,
    /// The store's ID, sent as Snap-Device-Store (default: the global store)
    #[arg(long)]
    store: Option<String>,
    /// Architecture, e.g. arm64
    #[arg(long)]
    arch: String,
    /// Channel, e.g. stable, edge/fix or 2.0/edge
    #[arg(long, default_value = "stable")]
    channel: String,
    /// Don't fetch the assertions
    #[arg(long)]
    no_assertions: bool,
    /// Draw a progress line on stderr
    #[arg(long)]
    progress: bool,
    /// Directory to download into (created 0700 if missing); a file there
    /// that still matches the store's digest is reused
    #[arg(long, value_name = "DIR")]
    dir: std::path::PathBuf,
    snap: String,
}

#[derive(Args)]
pub struct AssertionArgs {
    #[command(flatten)]
    cred: CredArgs,
    /// The store's ID, sent as Snap-Device-Store (default: the global store)
    #[arg(long)]
    store: Option<String>,
    /// Architecture for revision lookups outside the channel map
    #[arg(long)]
    arch: Option<String>,
    /// Also fetch what snapd needs before it accepts the assertion
    #[arg(long)]
    chain: bool,
    /// The assertion type, e.g. account, snap-revision
    kind: String,
    /// Primary-key headers: header=value
    headers: Vec<String>,
}

#[derive(Args)]
pub struct CredArgs {
    /// Read the credential from FILE instead of UBUNTU_STORE_AUTH
    #[arg(long, value_name = "FILE")]
    file: Option<std::path::PathBuf>,
}

#[derive(Args)]
pub struct StoreSnapsArgs {
    #[command(flatten)]
    cred: CredArgs,
    /// The store's ID
    #[arg(long)]
    store: String,
}

#[derive(Args)]
pub struct InfoArgs {
    #[command(flatten)]
    cred: CredArgs,
    /// The store's ID (default: the global store)
    #[arg(long)]
    store: Option<String>,
    /// Also each revision's components: `component <channel> <arch>
    /// <snap revision> <name> <kind> <revision> <version> <created-at>`
    #[arg(long)]
    components: bool,
    /// Look several snaps up, one after another on one connection, writing
    /// each answer to <dir>/info.<snap> (info.<snap>.none: not shown,
    /// info.<snap>.fail: the error) instead of printing it (info only)
    #[arg(long, value_name = "dir")]
    into: Option<std::path::PathBuf>,
    snap: String,
    /// More snaps, with --into
    more: Vec<String>,
}

#[derive(Args)]
pub struct ChannelMapsArgs {
    #[command(flatten)]
    cred: CredArgs,
    /// The store's ID (default: the global store)
    #[arg(long)]
    store: Option<String>,
    #[arg(required = true)]
    snaps: Vec<String>,
}

#[derive(Args)]
pub struct ReleasesArgs {
    #[command(flatten)]
    cred: CredArgs,
    snap: String,
}

#[derive(Args)]
pub struct MetricsArgs {
    #[command(flatten)]
    cred: CredArgs,
    /// The store's ID, for looking the snap up (default: the global store)
    #[arg(long)]
    store: Option<String>,
    /// The store's metric name, e.g. installed_base_by_channel
    #[arg(long)]
    metric: String,
    /// First day, YYYY-MM-DD
    #[arg(long)]
    from: String,
    /// Last day, YYYY-MM-DD
    #[arg(long)]
    to: String,
    /// Print the store's metric object instead of lines
    #[arg(long)]
    json: bool,
    snap: String,
}

#[derive(Args)]
pub struct PublishedArgs {
    #[command(flatten)]
    cred: CredArgs,
    /// Only this name
    #[arg(long)]
    name: Option<String>,
    /// Which sequences of each validation set: latest (the default), all,
    /// or a number
    #[arg(long, default_value = "latest")]
    sequence: String,
    /// Print the headers as a JSON array instead of lines
    #[arg(long)]
    json: bool,
    /// validation-set or confdb-schema
    kind: String,
}

#[derive(Args)]
pub struct PublishArgs {
    #[command(flatten)]
    cred: CredArgs,
    /// validation-set or confdb-schema
    kind: String,
}

#[derive(Args)]
pub struct FindArgs {
    #[command(flatten)]
    cred: CredArgs,
    /// The store's ID, sent as Snap-Device-Store (default: the global store)
    #[arg(long)]
    store: Option<String>,
    /// Architecture, e.g. arm64
    #[arg(long)]
    arch: Option<String>,
    /// A store category
    #[arg(long)]
    category: Option<String>,
    /// Every risk, not only stable
    #[arg(long)]
    all_risks: bool,
    /// Only the credential's private snaps
    #[arg(long)]
    private: bool,
    term: String,
}

#[derive(Args)]
pub struct ProbeArgs {
    #[command(flatten)]
    cred: CredArgs,
    /// The store's ID (default: the global store)
    #[arg(long)]
    store: Option<String>,
    /// Architecture, e.g. arm64
    #[arg(long)]
    arch: String,
    /// Channel, e.g. stable or 2.0/edge
    #[arg(long, default_value = "stable")]
    channel: String,
    /// Also check this component of the snap: its release, download and
    /// the two assertions snapd needs
    #[arg(long)]
    component: Option<String>,
    snap: String,
}

#[derive(Args)]
pub struct LoginArgs {
    /// File to create (mode 0600; must not exist)
    #[arg(long, value_name = "FILE", required_unless_present_any = ["check_card", "no_save"])]
    output: Option<std::path::PathBuf>,
    /// Comma-separated store permissions
    #[arg(long, value_delimiter = ',', default_value = DEFAULT_PERMISSIONS)]
    permissions: Vec<String>,
    /// Comma-separated snap names to restrict the credential to
    #[arg(long, value_delimiter = ',')]
    snaps: Vec<String>,
    /// Comma-separated channels to restrict the credential to
    #[arg(long, value_delimiter = ',')]
    channels: Vec<String>,
    /// Expiry, RFC 3339 (e.g. 2027-11-09T00:00:00+00:00)
    #[arg(long, value_name = "WHEN", required_unless_present = "check_card")]
    expires: Option<String>,
    /// Shown on the store dashboard next to the credential
    #[arg(long, default_value = "idiot-store")]
    description: String,
    /// The credential's name, for the card's title
    #[arg(long, default_value = "")]
    name: String,
    /// The store it is for, as the card shows it
    #[arg(long, value_name = "LABEL", default_value = "the active store")]
    store_label: String,
    /// The permissions the card offers: `name<TAB>description` lines
    #[arg(long, value_name = "FILE")]
    choices: Option<std::path::PathBuf>,
    /// Write what the login settled on here (expires=, permissions=,
    /// snaps=, channels=; never a secret), mode 0600
    #[arg(long, value_name = "FILE")]
    result: Option<std::path::PathBuf>,
    /// Line prompts, never the card
    #[arg(long)]
    plain: bool,
    /// Exit 0 when the card can be used here, else 1 saying why
    #[arg(long)]
    check_card: bool,
    /// When the login has store_admin, also swap it for a Model Service
    /// token (only possible now) and write it to <DIR>/.gateway.<account-id>,
    /// mode 0600; a failure only warns unless --no-save
    #[arg(long, value_name = "DIR")]
    gateway_token: Option<std::path::PathBuf>,
    /// Keep only the Model Service token, not the credential (a failure to
    /// get it is an error)
    #[arg(long, requires = "gateway_token")]
    no_save: bool,
    /// With --gateway-token: also look up this store's brand account; the
    /// result file (--result) gets `account=` and `brand=` lines
    #[arg(long, value_name = "STORE_ID", requires_all = ["gateway_token", "result"])]
    store_brand: Option<String>,
}

#[derive(Args)]
pub struct ModelServiceArgs {
    /// models, or signing-keys
    #[arg(value_parser = ["models", "signing-keys"])]
    kind: String,
    /// The brand's account ID (a store's brand-id, not its store ID)
    #[arg(long)]
    brand: String,
    /// The Model Service token's file (from login --gateway-token)
    #[arg(long, value_name = "FILE")]
    token: std::path::PathBuf,
}

#[derive(Args)]
pub struct WhoamiArgs {
    /// Read the credential from FILE instead of UBUNTU_STORE_AUTH
    #[arg(long, value_name = "FILE")]
    file: Option<std::path::PathBuf>,
}

#[derive(Args)]
pub struct ExpiryArgs {
    /// Read the credential from FILE instead of UBUNTU_STORE_AUTH
    #[arg(long, value_name = "FILE")]
    file: Option<std::path::PathBuf>,
}

#[derive(Args)]
pub struct RepairArgs {
    /// Only report: print `padded` instead of repairing
    #[arg(long)]
    check: bool,
    /// The credential file
    file: std::path::PathBuf,
}

fn main() -> ExitCode {
    if matches!(std::env::args().nth(1).as_deref(), Some("-V" | "--version")) {
        println!("{}", version::line("idiot-store"));
        return ExitCode::SUCCESS;
    }
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            let _ = e.print();
            return ExitCode::from(if e.use_stderr() { 1 } else { 0 });
        }
    };
    if macaroon::initialize().is_err() {
        eprintln!("idiot-store: cannot initialise crypto");
        return ExitCode::from(1);
    }
    let result = match cli.command {
        Commands::Login(args) => cmd::login::run(args),
        Commands::ModelService(args) => cmd::model_service::run(args),
        Commands::Whoami(args) => cmd::whoami::run(args),
        Commands::Expiry(args) => cmd::expiry::run(args),
        Commands::Repair(args) => cmd::repair::run(args),
        Commands::Permissions(args) => cmd::query::run_permissions(args),
        Commands::Account(args) => cmd::query::run_account(args),
        Commands::Keys(args) => cmd::query::run_keys(args),
        Commands::RegisterKey(args) => cmd::query::run_register_key(args),
        Commands::StoreSnaps(args) => cmd::query::run_store_snaps(args),
        Commands::StoreMembers(args) => cmd::query::run_store_members(args),
        Commands::Info(args) => cmd::query::run_info(args),
        Commands::ChannelMaps(args) => cmd::query::run_channel_maps(args),
        Commands::Releases(args) => cmd::query::run_releases(args),
        Commands::Probe(args) => cmd::query::run_probe(args),
        Commands::Metrics(args) => cmd::metrics::run(args),
        Commands::Published(args) => cmd::published::run_published(args),
        Commands::Publish(args) => cmd::published::run_publish(args),
        Commands::Find(args) => cmd::query::run_find(args),
        Commands::Tracks(args) => cmd::query::run_tracks(args),
        Commands::Assertion(args) => cmd::query::run_assertion(args),
        Commands::Download(args) => cmd::download::run(args),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("idiot-store: {e}");
            ExitCode::from(e.code)
        }
    }
}
