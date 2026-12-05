//! idiot-helper - the host-side work idiot can't do in POSIX sh.
//!
//! One subcommand per job, each a port of what python3 used to do:
//! parsing snapd's state and assertions, reading UEFI variable stores,
//! and talking to qemu's and swtpm's sockets, and resolving Ubuntu packages
//! for `idiot pkg`. Data goes to stdout, errors
//! to stderr. It never handles credentials and has no network code.
//!
//! Exit status: 0 ok, 1 a negative answer or invalid input, 2 usage or
//! unreadable input (each subcommand documents its own meaning).

use std::process::ExitCode;

mod assertion;
mod definition;
mod draft;
mod pkg;
mod pkg_contain;
mod py;
mod schema;
mod snapd_state;
mod sockets;
mod uefi_vars;
mod ui;
#[path = "../../version.rs"]
mod version;

const USAGE: &str = "usage: idiot-helper <command> [args...]

commands:
  assertion       summarise and verify a stream of snapd assertions
  draft           write, read and check unsigned assertion drafts (JSON)
  definition      read, check and write a classic image definition (YAML)
  uefi-vars       list the variables in an OVMF/AAVMF variable store
  snapd-state     read snapd state.json, redacted: records, reports, views
  qmp             send one QMP command to a running qemu
  port-free       succeed if a TCP port can be bound
  swtpm-shutdown  ask swtpm to shut down over its control socket
  console         relay the terminal to a VM's console socket (Ctrl-] ends)
  pkg-strip       strip archive Packages files into idiot's package index
  pkg-merge       merge the release index with verified update pockets
  pkg-resolve     resolve an install, upgrade or removal against a base
  pkg-search      search the package index by name and description
  pkg-show        print one package's index entry
  pkg-alternatives  the update-alternatives links a postinst would make
  pkg-vcmp        compare two Debian versions
  pkg-fresh       a snap's stage packages against a series' update pockets
  pkg-dearmor     an OpenPGP key (armoured or binary) as a gpgv keyring
  pkg-ppa         a PPA's key fingerprint, privacy and status from Launchpad
  pkg-commands    the commands index from an archive Contents file
  pkg-provides    the packages that ship a command
  pkg-contain     check a pkg change stays inside the prefix's root";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((cmd, rest)) = args.split_first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let code = match cmd.as_str() {
        "-h" | "--help" | "help" => {
            println!("{USAGE}");
            0
        }
        "-V" | "--version" => {
            println!("{}", version::line("idiot-helper"));
            0
        }
        "snapd-state" => snapd_state::run(rest),
        "assertion" => assertion::run(rest),
        "draft" => draft::run(rest),
        "definition" => definition::run(rest),
        "uefi-vars" => uefi_vars::run(rest),
        "qmp" => sockets::qmp(rest),
        "port-free" => sockets::port_free(rest),
        "swtpm-shutdown" => sockets::swtpm_shutdown(rest),
        "console" => sockets::console(rest),
        "ui" => ui::run(rest),
        "pkg-strip" => pkg::strip(rest),
        "pkg-merge" => pkg::merge(rest),
        "pkg-resolve" => pkg::resolve_cmd(rest),
        "pkg-search" => pkg::search(rest),
        "pkg-show" => pkg::show(rest),
        "pkg-alternatives" => pkg::alternatives(rest),
        "pkg-vcmp" => pkg::vcmp_cmd(rest),
        "pkg-fresh" => pkg::fresh_cmd(rest),
        "pkg-dearmor" => pkg::dearmor(rest),
        "pkg-ppa" => pkg::ppa(rest),
        "pkg-commands" => pkg::commands(rest),
        "pkg-provides" => pkg::provides(rest),
        "pkg-contain" => pkg_contain::run(rest),
        _ => {
            eprintln!("idiot-helper: unknown command: {cmd}\n{USAGE}");
            2
        }
    };
    ExitCode::from(code)
}
