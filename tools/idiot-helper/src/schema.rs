//! The keys of a classic image definition: one table that `definition
//! write`, `definition check`, `definition key` (what `idiot image define
//! --set` asks) and the definition sheet all read.
//!
//! Read from ubuntu-image's `internal/imagedefinition/image_definition.go`
//! at commit 06f1c3d (main, 2026-12-05). `artifacts.iso` is not in that
//! schema any more (it was until 2024): idiot still knows it, so an older
//! ubuntu-image's definitions are read, and says so when checking.
//!
//! A path is the keys joined with dots; `[]` stands for a list's entries.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ty {
    /// One line of text.
    Str,
    /// A whole number.
    Int,
    /// A file mode: ubuntu-image reads `0755` as octal.
    Mode,
    Bool,
    /// A list of plain values (`components`, a seed's `names`).
    Words,
    /// A list of mappings (`extra-snaps`, `fstab`).
    Entries,
    /// Text of several lines (cloud-init's files).
    Doc,
}

impl Ty {
    pub fn name(self) -> &'static str {
        match self {
            Ty::Str => "text",
            Ty::Int => "number",
            Ty::Mode => "mode",
            Ty::Bool => "boolean",
            Ty::Words => "words",
            Ty::Entries => "entries",
            Ty::Doc => "document",
        }
    }
}

#[derive(Debug)]
pub struct Key {
    pub path: &'static str,
    pub ty: Ty,
    /// ubuntu-image refuses the definition (or the entry) without it.
    pub required: bool,
    /// The values it takes, when they are fixed.
    pub values: &'static [&'static str],
    /// Never shown: a PPA's credentials, a user's password.
    pub secret: bool,
    /// What it is for, for the sheet's pane.
    pub about: &'static str,
}

const fn k(path: &'static str, ty: Ty, required: bool, about: &'static str) -> Key {
    Key {
        path,
        ty,
        required,
        values: &[],
        secret: false,
        about,
    }
}

const fn choice(
    path: &'static str,
    required: bool,
    values: &'static [&'static str],
    about: &'static str,
) -> Key {
    Key {
        path,
        ty: Ty::Str,
        required,
        values,
        secret: false,
        about,
    }
}

const fn secret(path: &'static str, about: &'static str) -> Key {
    Key {
        path,
        ty: Ty::Str,
        required: false,
        values: &[],
        secret: true,
        about,
    }
}

pub const ARCHES: &[&str] = &["amd64", "armhf", "arm64", "s390x", "ppc64el", "riscv64"];
pub const CLASSES: &[&str] = &["preinstalled", "cloud", "installer"];
pub const GADGET_TYPES: &[&str] = &["git", "directory", "prebuilt"];
pub const POCKETS: &[&str] = &["release", "security", "updates", "proposed"];
pub const PASSWORD_TYPES: &[&str] = &["hash", "text"];
pub const COMPRESSIONS: &[&str] = &["uncompressed", "bzip2", "gzip", "xz", "zstd"];

const POCKET: &str =
    "The newest pocket of the archive to use: release, security, updates or proposed.";
const VOLUME: &str =
    "The gadget's volume this disk is made from: needed when the gadget has several.";

use Ty::{Bool, Doc, Entries, Int, Mode, Str, Words};

pub const KEYS: &[Key] = &[
    k("name", Str, true, "The image's name: in identifiers and, unless set, its artifacts' file names."),
    k("display-name", Str, true, "The image's name for people."),
    k("revision", Int, false, "A number for this version of the definition."),
    choice("architecture", true, ARCHES, "The architecture the image is built for."),
    k("series", Str, true, "The Ubuntu series the image is built from."),
    choice("class", true, CLASSES, "The kind of image. preinstalled is written to the device's disk and booted as it is."),
    k("kernel", Str, false, "The kernel package installed in the image."),
    choice("gadget.type", true, GADGET_TYPES, "How the gadget is had: git (cloned and built), directory (built from a local tree) or prebuilt (used as it is)."),
    k("gadget.url", Str, false, "Where the gadget is: a git repository, or a file:// path."),
    k("gadget.branch", Str, false, "The git branch to build: main when left out."),
    k("gadget.ref", Str, false, "A git reference to build the gadget from."),
    k("gadget.target", Str, false, "The make target that builds the gadget."),
    k("model-assertion", Str, false, "A signed classic model, as a file:// path: the image is seeded with its snaps."),
    k("rootfs.components", Words, false, "The archive's components to use: main and restricted when left out."),
    k("rootfs.archive", Str, false, "The archive used as the apt source: ubuntu when left out."),
    k("rootfs.flavor", Str, false, "The flavor of Ubuntu to build, such as kubuntu: ubuntu when left out."),
    k("rootfs.mirror", Str, false, "The archive's address: Ubuntu's own when left out."),
    choice("rootfs.pocket", false, POCKETS, POCKET),
    k("rootfs.sources-list-deb822", Bool, false, "Whether the image's sources are written in the deb822 format (ubuntu.sources)."),
    k("rootfs.seed.urls", Words, true, "The git repositories that hold the seeds."),
    k("rootfs.seed.names", Words, true, "The seeds whose packages make the root filesystem."),
    k("rootfs.seed.branch", Str, false, "The seeds' branch: normally the series."),
    k("rootfs.seed.vcs", Bool, false, "Whether germinate reads the seeds with --vcs: true when left out."),
    k("rootfs.tarball.url", Str, true, "A root filesystem tarball to start from."),
    k("rootfs.tarball.gpg", Str, false, "Where the tarball's GPG signature is, checked before it is used."),
    k("rootfs.tarball.sha256sum", Str, false, "The tarball's SHA256, checked before it is used."),
    k("rootfs.archive-tasks", Words, false, "The archive's tasks to install, such as minimal or server."),
    k("customization.components", Words, false, "The archive's components the finished image uses: main, restricted and universe when left out."),
    choice("customization.pocket", false, POCKETS, "The newest pocket the finished image uses: release, security, updates or proposed."),
    k("customization.installer.preseeds", Words, false, "Preseed files for an installer image."),
    k("customization.installer.layers", Words, false, "The layers of a subiquity-based layered installer image."),
    k("customization.cloud-init.meta-data", Doc, false, "cloud-init's meta-data file, put in the image as it is."),
    k("customization.cloud-init.user-data", Doc, false, "cloud-init's user-data file, put in the image as it is."),
    k("customization.cloud-init.network-config", Doc, false, "cloud-init's network-config file, put in the image as it is."),
    k("customization.extra-ppas", Entries, false, "PPAs the image's packages may come from."),
    k("customization.extra-ppas.[].name", Str, true, "The PPA, as owner/name."),
    secret("customization.extra-ppas.[].auth", "A private PPA's credentials, as user:password. Never shown."),
    k("customization.extra-ppas.[].fingerprint", Str, false, "The fingerprint of the PPA's signing key: a private PPA needs it."),
    k("customization.extra-ppas.[].keep-enabled", Bool, false, "Whether the PPA stays in the finished image's sources: true when left out."),
    k("customization.extra-packages", Entries, false, "Packages installed on top of the root filesystem's own."),
    k("customization.extra-packages.[].name", Str, true, "The package's name."),
    k("customization.extra-snaps", Entries, false, "Snaps installed in the image."),
    k("customization.extra-snaps.[].name", Str, true, "The snap's name."),
    k("customization.extra-snaps.[].channel", Str, false, "The channel the snap is taken from, and follows: stable when left out."),
    k("customization.extra-snaps.[].store", Str, false, "The store the snap is taken from: canonical when left out."),
    k("customization.extra-snaps.[].revision", Int, false, "One revision of the snap, rather than what the channel has."),
    k("customization.fstab", Entries, false, "The image's /etc/fstab, one entry per line."),
    k("customization.fstab.[].label", Str, true, "The filesystem's label: the line starts LABEL=<label>."),
    k("customization.fstab.[].mountpoint", Str, true, "Where the filesystem is mounted."),
    k("customization.fstab.[].filesystem-type", Str, true, "The filesystem's type, such as ext4."),
    k("customization.fstab.[].mount-options", Str, false, "The mount options: defaults when left out."),
    k("customization.fstab.[].dump", Bool, false, "Whether dump backs the filesystem up: false when left out."),
    k("customization.fstab.[].fsck-order", Int, true, "When fsck checks it at boot: 1 for the root filesystem, 2 for others, 0 for never."),
    k("customization.manual.make-dirs", Entries, false, "Directories made in the image."),
    k("customization.manual.make-dirs.[].path", Str, true, "The directory's path in the image."),
    k("customization.manual.make-dirs.[].permissions", Mode, false, "The directory's mode, in octal: 0755 when left out."),
    k("customization.manual.copy-file", Entries, false, "Files copied into the image."),
    k("customization.manual.copy-file.[].source", Str, true, "The file to copy, on this machine."),
    k("customization.manual.copy-file.[].destination", Str, true, "Where it goes in the image."),
    k("customization.manual.execute", Entries, false, "Programs run inside the image while it is built."),
    k("customization.manual.execute.[].path", Str, true, "The program's path in the image."),
    k("customization.manual.touch-file", Entries, false, "Empty files made in the image."),
    k("customization.manual.touch-file.[].path", Str, true, "The file's path in the image."),
    k("customization.manual.add-group", Entries, false, "Groups added to the image."),
    k("customization.manual.add-group.[].name", Str, true, "The group's name."),
    k("customization.manual.add-group.[].id", Str, false, "The group's ID: the next free one when left out."),
    k("customization.manual.add-user", Entries, false, "Users added to the image."),
    k("customization.manual.add-user.[].name", Str, true, "The user's login name."),
    k("customization.manual.add-user.[].id", Str, false, "The user's ID: the next free one when left out."),
    secret("customization.manual.add-user.[].password", "The user's password, or its hash. Never shown."),
    choice("customization.manual.add-user.[].password-type", false, PASSWORD_TYPES, "Whether the password is a hash or plain text: hash when left out."),
    k("artifacts.img", Entries, false, "Disk images the build writes."),
    k("artifacts.img.[].name", Str, true, "The disk image's file name."),
    k("artifacts.img.[].volume", Str, false, VOLUME),
    k("artifacts.iso", Entries, false, "ISO images (ubuntu-image before 2025 only)."),
    k("artifacts.iso.[].name", Str, true, "The ISO's file name."),
    k("artifacts.iso.[].volume", Str, false, VOLUME),
    k("artifacts.iso.[].xorriso-command", Str, false, "The xorriso command that makes the ISO, in place of ubuntu-image's own."),
    k("artifacts.qcow2", Entries, false, "QCOW2 disk images the build writes."),
    k("artifacts.qcow2.[].name", Str, true, "The QCOW2 image's file name."),
    k("artifacts.qcow2.[].volume", Str, false, VOLUME),
    k("artifacts.manifest.name", Str, true, "The file listing the image's packages and their versions."),
    k("artifacts.manifest-v2.name", Str, true, "The package list in ubuntu-image's second manifest format."),
    k("artifacts.filelist.name", Str, true, "The file listing every file in the image."),
    k("artifacts.changelog.name", Str, true, "The file of changes since the last build."),
    k("artifacts.rootfs-tarball.name", Str, true, "The root filesystem as a tarball."),
    choice("artifacts.rootfs-tarball.compression", false, COMPRESSIONS, "How the tarball is compressed: uncompressed when left out."),
];

/// `path` with each list index as `[]`: how the table spells it.
pub fn pattern(path: &str) -> String {
    path.split('.')
        .map(|s| {
            if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) {
                "[]"
            } else {
                s
            }
        })
        .collect::<Vec<_>>()
        .join(".")
}

/// The key at `path`. For one word of a `Words` key (`rootfs.components.0`)
/// the second value is true: the word itself is text.
pub fn key(path: &str) -> Option<(&'static Key, bool)> {
    let pat = pattern(path);
    if let Some(k) = KEYS.iter().find(|k| k.path == pat) {
        return Some((k, false));
    }
    let list = pat.strip_suffix(".[]")?;
    KEYS.iter()
        .find(|k| k.path == list && k.ty == Words)
        .map(|k| (k, true))
}

/// The type a value written at `path` has: a word of a list is text.
pub fn scalar_type(path: &str) -> Option<Ty> {
    match key(path)? {
        (_, true) => Some(Str),
        (k, false) if !matches!(k.ty, Words | Entries) => Some(k.ty),
        _ => None,
    }
}

/// The keys of the entries of the list at `list` (a pattern or a path).
pub fn entry_keys(list: &str) -> Vec<&'static Key> {
    let prefix = format!("{}.[].", pattern(list));
    KEYS.iter()
        .filter(|k| k.path.starts_with(&prefix))
        .collect()
}

/// The keys a mapping at `at` (a pattern; empty for the top) may hold.
pub fn children(at: &str) -> Vec<&'static str> {
    let prefix = if at.is_empty() {
        String::new()
    } else {
        format!("{at}.")
    };
    let mut out: Vec<&str> = Vec::new();
    for k in KEYS {
        if let Some(rest) = k.path.strip_prefix(prefix.as_str()) {
            let first = rest.split('.').next().unwrap_or(rest);
            if first != "[]" && !out.contains(&first) {
                out.push(first);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_is_found_and_described() {
        for k in KEYS {
            let path = k.path.replace("[]", "0");
            assert_eq!(key(&path).map(|(f, _)| f.path), Some(k.path));
            assert!(!k.about.is_empty(), "{}", k.path);
        }
        assert_eq!(scalar_type("rootfs.components.2"), Some(Str));
        assert_eq!(scalar_type("rootfs.components"), None);
        assert_eq!(scalar_type("customization.fstab.0.dump"), Some(Bool));
        assert_eq!(scalar_type("customization.fstab.0.colour"), None);
        assert_eq!(scalar_type("rootfs.seed.pocket"), None);
    }

    /// The struct fields of ubuntu-image's schema at the pinned commit
    /// (yaml tags, by struct): every one has a row.
    #[test]
    fn upstream_fields_all_have_rows() {
        let upstream = [
            ("", "name display-name revision architecture series kernel gadget model-assertion rootfs customization artifacts class"),
            ("gadget", "ref target branch type url"),
            ("rootfs", "components archive flavor mirror pocket seed tarball archive-tasks sources-list-deb822"),
            ("rootfs.seed", "branch urls names vcs"),
            ("rootfs.tarball", "url gpg sha256sum"),
            ("customization", "components pocket installer cloud-init extra-ppas extra-packages extra-snaps fstab manual"),
            ("customization.installer", "preseeds layers"),
            ("customization.cloud-init", "meta-data user-data network-config"),
            ("customization.extra-ppas.[]", "name auth fingerprint keep-enabled"),
            ("customization.extra-packages.[]", "name"),
            ("customization.extra-snaps.[]", "name revision store channel"),
            ("customization.manual", "make-dirs copy-file execute touch-file add-group add-user"),
            ("customization.fstab.[]", "label mountpoint filesystem-type mount-options dump fsck-order"),
            ("customization.manual.make-dirs.[]", "path permissions"),
            ("customization.manual.copy-file.[]", "destination source"),
            ("customization.manual.execute.[]", "path"),
            ("customization.manual.touch-file.[]", "path"),
            ("customization.manual.add-group.[]", "name id"),
            ("customization.manual.add-user.[]", "name id password password-type"),
            ("artifacts", "img qcow2 manifest manifest-v2 filelist changelog rootfs-tarball"),
            ("artifacts.img.[]", "name volume"),
            ("artifacts.qcow2.[]", "name volume"),
            ("artifacts.manifest", "name"),
            ("artifacts.manifest-v2", "name"),
            ("artifacts.filelist", "name"),
            ("artifacts.changelog", "name"),
            ("artifacts.rootfs-tarball", "name compression"),
        ];
        for (at, fields) in upstream {
            let have: Vec<&str> = if let Some(list) = at.strip_suffix(".[]") {
                entry_keys(list)
                    .iter()
                    .map(|k| k.path.rsplit('.').next().unwrap())
                    .collect()
            } else {
                children(at)
            };
            for f in fields.split(' ') {
                assert!(have.contains(&f), "{at}: no {f} (have {have:?})");
            }
        }
    }
}
