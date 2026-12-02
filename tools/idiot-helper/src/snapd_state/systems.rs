//! The Systems view: a device's recovery systems, merged from the state
//! (`data.seeded-systems`, newest first, and `data.default-recovery-system`)
//! with what `idiot inspect state` read beside it, a small `systems` file:
//!
//! ```text
//! source seed|state-only
//! seed <label> <brand-id> <model> <revision> <grade> <timestamp>
//! modeenv <key> <value>      (mode, recovery_system, current_recovery_systems,
//!                             good_recovery_systems; lists comma-separated)
//! ```
//!
//! Read-only: nothing here offers to change the device.

use super::{data, py_str, width, Colors};
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap};

/// What sh read beside the state.
#[derive(Debug, Default, PartialEq)]
pub struct Beside {
    /// The source had a seed and it was looked at.
    pub seed_read: bool,
    pub seed: Vec<SeedSystem>,
    pub modeenv: HashMap<String, String>,
}

/// A `systems/<label>` directory of the seed, with its model's headers.
#[derive(Debug, PartialEq, Clone)]
pub struct SeedSystem {
    pub label: String,
    pub brand: String,
    pub model: String,
    pub revision: String,
    pub grade: String,
    pub timestamp: String,
}

/// One recovery system, merged.
#[derive(Debug, PartialEq)]
pub struct System {
    pub label: String,
    pub brand: String,
    pub model: String,
    pub revision: String,
    pub grade: String,
    pub timestamp: String,
    /// When it was seeded from (empty: never).
    pub seed_time: String,
    pub current: bool,
    pub default: bool,
    pub recovery: bool,
    pub good: bool,
    /// In `seeded-systems`.
    pub seeded: bool,
    /// In the seed; None when the seed wasn't read.
    pub in_seed: Option<bool>,
    pub made_default: String,
    pub seed_refresh: bool,
    /// Its index in `seeded-systems`, for the Tree.
    pub seeded_index: Option<usize>,
}

/// The `systems` file sh writes; without one, a state-only source.
pub fn parse_beside(text: &str) -> Beside {
    let mut b = Beside::default();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match f.as_slice() {
            ["source", s] => b.seed_read = *s == "seed",
            ["seed", label, rest @ ..] if !label.is_empty() => {
                let g = |i: usize| rest.get(i).copied().unwrap_or("").to_string();
                b.seed.push(SeedSystem {
                    label: label.to_string(),
                    brand: g(0),
                    model: g(1),
                    revision: g(2),
                    grade: g(3),
                    timestamp: g(4),
                });
            }
            ["modeenv", k, v] => {
                b.modeenv.insert(k.to_string(), v.to_string());
            }
            _ => {}
        }
    }
    b
}

fn text(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(v) => py_str(v),
    }
}

fn list(b: &Beside, key: &str) -> BTreeSet<String> {
    b.modeenv
        .get(key)
        .map(|v| {
            v.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// The mode modeenv names, run when it wasn't read.
pub fn mode(b: &Beside) -> &str {
    b.modeenv.get("mode").map_or("run", String::as_str)
}

/// The rows, in label order: every label in the state, the seed or modeenv.
pub fn merge(state: &Value, b: &Beside) -> Vec<System> {
    let d = data(state);
    let seeded: Vec<&Value> = d
        .and_then(|d| d.get("seeded-systems"))
        .and_then(Value::as_array)
        .map(|a| a.iter().collect())
        .unwrap_or_default();
    let default = d.and_then(|d| d.get("default-recovery-system"));
    let default_label = text(default.and_then(|v| v.get("system")));
    let recovery = list(b, "current_recovery_systems");
    let good = list(b, "good_recovery_systems");
    let current = if mode(b) == "run" {
        seeded
            .first()
            .map(|s| text(s.get("system")))
            .unwrap_or_default()
    } else {
        b.modeenv
            .get("recovery_system")
            .cloned()
            .unwrap_or_default()
    };
    let mut labels: BTreeSet<String> = BTreeSet::new();
    labels.extend(seeded.iter().map(|s| text(s.get("system"))));
    labels.extend(b.seed.iter().map(|s| s.label.clone()));
    labels.extend(recovery.iter().cloned());
    labels.extend(good.iter().cloned());
    if !default_label.is_empty() {
        labels.insert(default_label.clone());
    }
    if let Some(r) = b.modeenv.get("recovery_system") {
        labels.insert(r.clone());
    }
    labels.remove("");
    labels
        .into_iter()
        .map(|label| {
            let idx = seeded.iter().position(|s| text(s.get("system")) == label);
            let st = idx.map(|i| seeded[i]);
            let seed = b.seed.iter().find(|s| s.label == label);
            let dflt = (label == default_label).then_some(default).flatten();
            // the model's headers: the seed's, else what the state recorded
            let from_state = |k: &str| st.or(dflt).map(|v| text(v.get(k))).unwrap_or_default();
            let pick = |seed_v: Option<&String>, k: &str| match seed_v {
                Some(v) if !v.is_empty() => v.clone(),
                _ => from_state(k),
            };
            let mut revision = pick(seed.map(|s| &s.revision), "revision");
            if revision.is_empty() && (seed.is_some() || st.is_some() || dflt.is_some()) {
                revision = "0".into();
            }
            System {
                brand: pick(seed.map(|s| &s.brand), "brand-id"),
                model: pick(seed.map(|s| &s.model), "model"),
                revision,
                grade: seed.map(|s| s.grade.clone()).unwrap_or_default(),
                timestamp: pick(seed.map(|s| &s.timestamp), "timestamp"),
                seed_time: st.map(|s| text(s.get("seed-time"))).unwrap_or_default(),
                current: label == current,
                default: label == default_label,
                recovery: recovery.contains(&label),
                good: good.contains(&label),
                seeded: st.is_some(),
                in_seed: b.seed_read.then(|| seed.is_some()),
                made_default: dflt
                    .map(|v| text(v.get("time-made-default")))
                    .unwrap_or_default(),
                seed_refresh: st
                    .and_then(|s| s.get("seed-refresh"))
                    .is_some_and(super::truthy),
                seeded_index: idx,
                label,
            }
        })
        .collect()
}

/// The actions snapd offers for a system, as it decides them in
/// overlord/devicestate/devicemgr.go (defaultSystemActions,
/// currentSystemActions, recoverSystemActions): (mode, title).
pub fn actions(s: &System, mode: &str) -> Vec<(&'static str, &'static str)> {
    const DEFAULT: &[(&str, &str)] = &[
        ("install", "Install"),
        ("recover", "Recover"),
        ("factory-reset", "Factory reset"),
    ];
    const CURRENT: &[(&str, &str)] = &[
        ("install", "Reinstall"),
        ("recover", "Recover"),
        ("factory-reset", "Factory reset"),
        ("run", "Run normally"),
    ];
    const RECOVER: &[(&str, &str)] = &[
        ("install", "Reinstall"),
        ("factory-reset", "Factory reset"),
        ("run", "Run normally"),
    ];
    match (s.current, mode) {
        (true, "recover") => RECOVER.to_vec(),
        (true, _) => CURRENT.to_vec(),
        _ => DEFAULT.to_vec(),
    }
}

fn flags(s: &System, b: &Beside) -> Vec<&'static str> {
    let mut f = Vec::new();
    if s.current {
        f.push("current");
    }
    if s.default {
        f.push("default");
    }
    if s.recovery {
        f.push("recovery");
    }
    if s.good {
        f.push("good");
    }
    if s.in_seed == Some(true) && !s.seeded {
        f.push("not seeded");
    }
    if b.seed_read && s.in_seed == Some(false) {
        f.push("missing");
    }
    f
}

/// The note for the top line: the seed wasn't read, or none at all.
pub fn note(state: &Value, b: &Beside) -> Option<String> {
    if merge(state, b).is_empty() {
        Some("no recovery systems: not an Ubuntu Core 20+ system".into())
    } else if !b.seed_read {
        Some("the seed wasn't read: only what the state records".into())
    } else {
        None
    }
}

/// `<label>\t<display>` rows, as the other views' lists.
pub fn list_systems(state: &Value, b: &Beside, c: &Colors) -> String {
    let rows = merge(state, b);
    if rows.is_empty() {
        return "\t(none) — not an Ubuntu Core 20+ system\n".into();
    }
    let model = |s: &System| {
        if s.brand.is_empty() && s.model.is_empty() {
            "-".to_string()
        } else {
            format!("{}/{}", s.brand, s.model)
        }
    };
    let wl = rows.iter().map(|s| width(&s.label)).max().unwrap_or(0);
    let wm = rows.iter().map(|s| width(&model(s))).max().unwrap_or(0);
    let wr = rows.iter().map(|s| width(&s.revision)).max().unwrap_or(0);
    let mut out = String::new();
    for s in &rows {
        let fl = flags(s, b);
        let colored: Vec<String> = fl
            .iter()
            .map(|f| match *f {
                "current" => format!("{}{f}{}", c.green, c.reset),
                "missing" | "not seeded" => format!("{}{f}{}", c.yellow, c.reset),
                _ => f.to_string(),
            })
            .collect();
        // the flags before the seed date: they matter more in a narrow pane
        let seeded: String = s.seed_time.chars().take(10).collect();
        let wf = rows
            .iter()
            .map(|r| width(&flags(r, b).join(", ")))
            .max()
            .unwrap_or(0);
        out += &format!(
            "{}\t{}{}{}{}  {}{}  {}{:>wr$}{}  {}{}  {}{}{}\n",
            s.label,
            c.cyan,
            s.label,
            c.reset,
            " ".repeat(wl - width(&s.label)),
            model(s),
            " ".repeat(wm - width(&model(s))),
            c.dim,
            s.revision,
            c.reset,
            colored.join(", "),
            " ".repeat(wf - width(&fl.join(", "))),
            c.dim,
            if seeded.is_empty() { "-" } else { &seeded },
            c.reset
        );
    }
    out
}

/// One system's detail.
pub fn show_system(
    state: &Value,
    b: &Beside,
    label: &str,
    c: &Colors,
) -> Result<String, super::views::NotFound> {
    let rows = merge(state, b);
    let s = rows
        .iter()
        .find(|s| s.label == label)
        .ok_or_else(|| super::views::NotFound(format!("no recovery system {label}")))?;
    let dash = |v: &str| {
        if v.is_empty() {
            "-".to_string()
        } else {
            v.to_string()
        }
    };
    let mut out = format!("{}{}{}{}\n", c.bold, c.cyan, s.label, c.reset);
    out += &format!(
        "  model:        {}/{}  revision {}\n",
        dash(&s.brand),
        dash(&s.model),
        dash(&s.revision)
    );
    out += &format!("  grade:        {}\n", dash(&s.grade));
    out += &format!("  timestamp:    {}\n", dash(&s.timestamp));
    out += &format!(
        "  seeded:       {}\n",
        if s.seeded {
            dash(&s.seed_time)
        } else {
            "never".into()
        }
    );
    if s.seeded {
        out += &format!(
            "  seed refresh: {}\n",
            if s.seed_refresh { "yes" } else { "no" }
        );
    }
    if s.default {
        out += &format!("  default since {}\n", dash(&s.made_default));
    }
    let fl = flags(s, b);
    out += &format!(
        "  flags:        {}\n",
        if fl.is_empty() {
            "-".into()
        } else {
            fl.join(", ")
        }
    );
    out += &format!(
        "\n{}snapd offers ({} mode; derived by idiot, not asked of snapd):{}\n",
        c.dim,
        mode(b),
        c.reset
    );
    for (_, title) in actions(s, mode(b)) {
        out += &format!("  {title}\n");
    }
    Ok(out)
}

/// The rows as the JSON array `--view systems --json` prints.
pub fn json_systems(state: &Value, b: &Beside) -> Value {
    let m = mode(b).to_string();
    Value::Array(
        merge(state, b)
            .iter()
            .map(|s| {
                let null_if = |v: &str| if v.is_empty() { Value::Null } else { json!(v) };
                json!({
                    "label": s.label,
                    "brand-id": null_if(&s.brand),
                    "model": null_if(&s.model),
                    "revision": null_if(&s.revision),
                    "grade": null_if(&s.grade),
                    "timestamp": null_if(&s.timestamp),
                    "seed-time": null_if(&s.seed_time),
                    "current": s.current,
                    "default": s.default,
                    "recovery": s.recovery,
                    "good": s.good,
                    "seeded": s.seeded,
                    "in-seed": s.in_seed,
                    "actions": actions(s, &m).iter().map(|(a, _)| *a).collect::<Vec<_>>(),
                })
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> Value {
        serde_json::from_str(include_str!("../testdata/systems-state.json")).unwrap()
    }

    fn beside() -> Beside {
        parse_beside(include_str!("../testdata/systems.txt"))
    }

    fn row<'a>(rows: &'a [System], l: &str) -> &'a System {
        rows.iter().find(|s| s.label == l).unwrap()
    }

    #[test]
    fn two_systems_after_a_remodel() {
        let rows = merge(&state(), &beside());
        let labels: Vec<&str> = rows.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, ["20240603", "20241110", "20250101"]);
        let new = row(&rows, "20241110");
        assert!(new.current && new.default && new.recovery && new.good);
        assert_eq!(new.model, "kiosk");
        let old = row(&rows, "20240603");
        assert!(!old.current && !old.default && old.recovery && !old.good);
        assert!(!new.seed_time.is_empty() && !old.seed_time.is_empty());
    }

    #[test]
    fn never_seeded_from() {
        let b = beside();
        let rows = merge(&state(), &b);
        let s = row(&rows, "20250101");
        assert!(s.seed_time.is_empty() && !s.seeded && s.in_seed == Some(true));
        assert_eq!(flags(s, &b), ["not seeded"]);
        let a: Vec<&str> = actions(s, "run").iter().map(|x| x.1).collect();
        assert_eq!(a, ["Install", "Recover", "Factory reset"]);
    }

    #[test]
    fn actions_on_the_current_system() {
        let rows = merge(&state(), &beside());
        let a: Vec<&str> = actions(row(&rows, "20241110"), "run")
            .iter()
            .map(|x| x.1)
            .collect();
        assert_eq!(a, ["Reinstall", "Recover", "Factory reset", "Run normally"]);
        let out = show_system(&state(), &beside(), "20241110", &Colors::fixed(false))
            .ok()
            .unwrap();
        assert!(out.contains("derived by idiot"));
    }

    #[test]
    fn a_state_file() {
        let b = parse_beside("");
        let rows = merge(&state(), &b);
        assert_eq!(rows.len(), 2);
        assert!(row(&rows, "20241110").current);
        assert!(rows.iter().all(|s| s.in_seed.is_none()
            && !flags(s, &b)
                .iter()
                .any(|f| *f == "not seeded" || *f == "missing")));
        assert!(note(&state(), &b).unwrap().contains("seed wasn't read"));
    }

    #[test]
    fn a_classic_host() {
        let st: Value = serde_json::from_str(r#"{"data": {"snaps": {}}}"#).unwrap();
        let b = parse_beside("source\tseed\n");
        assert!(merge(&st, &b).is_empty());
        assert!(list_systems(&st, &b, &Colors::fixed(false)).contains("(none)"));
        assert!(note(&st, &b).unwrap().contains("Ubuntu Core 20+"));
    }

    #[test]
    fn missing_from_the_seed() {
        let mut b = beside();
        b.seed.retain(|s| s.label != "20240603");
        let rows = merge(&state(), &b);
        let s = row(&rows, "20240603");
        assert_eq!(s.in_seed, Some(false));
        assert!(flags(s, &b).contains(&"missing"));
        assert_eq!(s.revision, "1"); // from the state's record
    }

    #[test]
    fn recover_mode_current_from_modeenv() {
        let mut b = beside();
        b.modeenv.insert("mode".into(), "recover".into());
        b.modeenv
            .insert("recovery_system".into(), "20240603".into());
        let rows = merge(&state(), &b);
        assert!(row(&rows, "20240603").current);
        assert!(!row(&rows, "20241110").current);
        let a: Vec<&str> = actions(row(&rows, "20240603"), "recover")
            .iter()
            .map(|x| x.0)
            .collect();
        assert!(!a.contains(&"recover"));
    }

    #[test]
    fn json_shape() {
        let j = json_systems(&state(), &beside());
        let back: Value = serde_json::from_str(&j.to_string()).unwrap();
        let first = &back[0];
        for k in [
            "label",
            "brand-id",
            "model",
            "revision",
            "grade",
            "timestamp",
            "seed-time",
            "current",
            "default",
            "recovery",
            "good",
            "seeded",
            "in-seed",
            "actions",
        ] {
            assert!(first.get(k).is_some(), "{k}");
        }
        assert_eq!(back[2]["seed-time"], Value::Null);
        assert_eq!(back[2]["in-seed"], true);
        assert_eq!(
            back[1]["actions"],
            json!(["install", "recover", "factory-reset", "run"])
        );
        let st = json_systems(&state(), &parse_beside(""));
        assert_eq!(st[0]["in-seed"], Value::Null);
    }
}
