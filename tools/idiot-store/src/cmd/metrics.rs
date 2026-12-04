//! `metrics`: one store metric of a snap, as lines for `idiot store
//! metrics` to draw (or the store's metric object with --json).

use super::query::credential;
use super::Failure;
use crate::MetricsArgs;
use idiot_store::store::credential::permissions;
use idiot_store::store::metrics::{self, Metric, MetricsRefusal};
use idiot_store::store::query::{self, Auth};

pub fn run(args: MetricsArgs) -> Result<(), Failure> {
    for d in [&args.from, &args.to] {
        if !metrics::is_date(d) {
            return Err(Failure::local(format!("{d}: not a YYYY-MM-DD date")));
        }
    }
    let cred = credential(&args.cred)?
        .ok_or_else(|| Failure::local("UBUNTU_STORE_AUTH is not set (or use --file)"))?;
    let mut auth = Auth::new(&cred);
    let Some(info) = query::info(Some(&mut auth), &args.snap, args.store.as_deref())? else {
        return Err(Failure::not_found(&args.snap));
    };
    match metrics::metrics(&mut auth, &info.id, &args.metric, &args.from, &args.to)? {
        Ok(m) if args.json => {
            let out = serde_json::to_string_pretty(&m.raw)
                .map_err(|e| Failure::local(format!("cannot print the metric: {e}")))?;
            outln!("{out}");
        }
        Ok(m) => {
            for l in lines(&m) {
                outln!("{l}");
            }
        }
        Err(r) => outln!("{}", refusal_line(r, |p| has_permission(&cred, p))),
    }
    Ok(())
}

/// The `refused …` line for `r`. The store says a permission is missing
/// for any snap the account can't read, even when the credential has it
/// (`held`): that is a snap it neither publishes nor collaborates on.
fn refusal_line(r: MetricsRefusal, held: impl Fn(&str) -> bool) -> String {
    match r {
        MetricsRefusal::Permission(p) if !held(&p) => format!("refused\tpermission\t{p}"),
        _ => "refused\tnot-collaborator".to_string(),
    }
}

/// Whether the credential's own caveats grant `perm` (offline); unknown
/// counts as not, so the shell still names the permission.
fn has_permission(cred: &str, perm: &str) -> bool {
    permissions(cred).is_ok_and(|ps| ps.iter().any(|p| p == perm))
}

/// `s` with tabs and newlines as spaces, so it stays one field, and any
/// other control character as text (the store's words go to a terminal).
fn field(s: &str) -> String {
    idiot_ui::show_controls(&s.replace(['\t', '\n', '\r'], " "))
}

/// The `status`, `date` and `series` lines of a metric.
fn lines(m: &Metric) -> Vec<String> {
    let mut out = vec![format!("status\t{}", field(&m.status))];
    if !m.buckets.is_empty() {
        let dates: Vec<String> = m.buckets.iter().map(|d| field(d)).collect();
        out.push(format!("date\t{}", dates.join("\t")));
    }
    for s in &m.series {
        let released = match s.released {
            Some(true) => "1",
            Some(false) => "0",
            None => "-",
        };
        let values: Vec<String> = s
            .values
            .iter()
            .map(|v| v.as_deref().map_or("-".into(), field))
            .collect();
        let name = if s.name.is_empty() {
            "-".into()
        } else {
            field(&s.name)
        };
        out.push(format!("series\t{name}\t{released}\t{}", values.join("\t")));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use idiot_store::store::query::Reply;
    use reqwest::StatusCode;

    #[test]
    fn refusals() {
        let perm = || MetricsRefusal::Permission("package_metrics".into());
        assert_eq!(
            refusal_line(perm(), |_| false),
            "refused\tpermission\tpackage_metrics"
        );
        assert_eq!(refusal_line(perm(), |_| true), "refused\tnot-collaborator");
        assert_eq!(
            refusal_line(MetricsRefusal::NotCollaborator, |_| false),
            "refused\tnot-collaborator"
        );
    }

    #[test]
    fn lines_from_fixture() {
        let path = format!(
            "{}/src/testdata/store/metrics-channel.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let reply = Reply {
            status: StatusCode::OK,
            body: std::fs::read_to_string(path).unwrap(),
            wants_refresh: false,
        };
        let m = metrics::parse_metrics(&reply).unwrap().unwrap();
        assert_eq!(
            lines(&m),
            [
                "status\tOK",
                "date\t2026-11-27\t2026-11-28\t2026-11-29",
                "series\tlatest/stable\t1\t120\t124\t131",
                "series\tlatest/edge\t1\t7\t-\t9",
                "series\t1.0/stable\t0\t3\t2\t0",
            ]
        );
    }
}
