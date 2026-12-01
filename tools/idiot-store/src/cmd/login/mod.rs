//! `login`: the card on a terminal that can hold it (`card`), else the
//! line prompts.

pub mod card;

use super::Failure;
use crate::LoginArgs;
use idiot_store::store::login::{Login, Restrictions};
use idiot_store::StoreError;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::OpenOptionsExt;

/// Whether to ask in the card: not `--plain` or `IDIOT_UI=plain`, and a
/// terminal that can hold it (else why not).
fn card_wanted(args: &LoginArgs) -> Result<(), String> {
    if args.plain || std::env::var("IDIOT_UI").as_deref() == Ok("plain") {
        return Err("plain prompts asked for".into());
    }
    idiot_ui::card_usable(card::HEIGHT)
}

/// Create `path` (0600, must not exist) holding `data`.
fn write_private(path: &std::path::Path, data: &[u8]) -> Result<(), Failure> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(|e| Failure::local(format!("{}: {e}", path.display())))?;
    file.write_all(data)?;
    Ok(())
}

fn read_choices(args: &LoginArgs) -> Result<Vec<(String, String)>, Failure> {
    let Some(p) = &args.choices else {
        return Ok(args
            .permissions
            .iter()
            .map(|p| (p.clone(), String::new()))
            .collect());
    };
    let text =
        std::fs::read_to_string(p).map_err(|e| Failure::local(format!("{}: {e}", p.display())))?;
    Ok(text
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let (n, d) = l.split_once('\t').unwrap_or((l, ""));
            (n.to_string(), d.to_string())
        })
        .collect())
}

pub fn run(args: LoginArgs) -> Result<(), Failure> {
    if args.check_card {
        return card_wanted(&args).map_err(|e| Failure::local(format!("the login card {e}")));
    }
    let (Some(output), Some(expires)) = (args.output.clone(), args.expires.clone()) else {
        return Err(Failure::local("--output and --expires are needed"));
    };
    // fail before prompting, not after a successful login
    if output.exists() {
        return Err(Failure::local(format!(
            "{}: already exists",
            output.display()
        )));
    }
    if let Some(r) = &args.result {
        if r.exists() {
            return Err(Failure::local(format!("{}: already exists", r.display())));
        }
    }

    let restrictions = Restrictions {
        permissions: args
            .permissions
            .iter()
            .filter(|p| !p.is_empty())
            .cloned()
            .collect(),
        description: args.description.clone(),
        expires,
        snaps: args.snaps.clone(),
        channels: args.channels.clone(),
    };

    let settled = if card_wanted(&args).is_ok() {
        login_card(&args, &output, &restrictions)?
    } else {
        login_plain(&output, &restrictions)?;
        restrictions
    };
    if let Some(r) = &args.result {
        let lines = format!(
            "expires={}\npermissions={}\nsnaps={}\nchannels={}\n",
            settled.expires,
            settled.permissions.join(","),
            settled.snaps.join(","),
            settled.channels.join(",")
        );
        write_private(r, lines.as_bytes())?;
    }
    Ok(())
}

/// The card; what the credential was made with.
fn login_card(
    args: &LoginArgs,
    output: &std::path::Path,
    r: &Restrictions,
) -> Result<Restrictions, Failure> {
    let mut c = card::Card::new(
        card::Start {
            name: args.name.clone(),
            store: args.store_label.clone(),
            choices: read_choices(args)?,
            permissions: r.permissions.clone(),
            snaps: r.snaps.clone(),
            channels: r.channels.clone(),
            expires: r.expires.clone(),
            description: r.description.clone(),
        },
        card::Real::default(),
        idiot_ui::theme::Theme::from_env(),
    );
    idiot_ui::set_prefix("idiot-store");
    let code = idiot_ui::run_card(&mut c, card::HEIGHT);
    let cred = c.credential.take();
    match (c.outcome(), cred) {
        (Some(card::Outcome::Saved), Some(cred)) => {
            write_private(output, cred.as_bytes())?;
            c.restrictions().map_err(Failure::local)
        }
        (Some(card::Outcome::Failed(m, code)), _) => Err(Failure {
            code: *code,
            message: m.clone(),
        }),
        (Some(card::Outcome::Cancelled), _) => Err(Failure {
            code: 1,
            message: "cancelled: nothing saved".into(),
        }),
        _ => Err(Failure {
            code,
            message: "the login didn't finish: nothing saved".into(),
        }),
    }
}

/// The line prompts, as before the card.
fn login_plain(output: &std::path::Path, restrictions: &Restrictions) -> Result<(), Failure> {
    let email = prompt_line("Email: ")?;
    if email.is_empty() {
        return Err(Failure::local("no email given: nothing saved"));
    }
    let password = rpassword::prompt_password("Password: ")?;

    let login = Login::start(restrictions)?;
    let credential = match login.finish(&email, &password, None) {
        Err(StoreError::TwoFactorRequired) => {
            let otp = rpassword::prompt_password("One-time password: ")?;
            login.finish(&email, &password, Some(otp.trim()))?
        }
        other => other?,
    };
    write_private(output, credential.as_bytes())
}

/// Prompts on the terminal (not stdin/stdout, which may be redirected) and
/// reads one echoed line.
fn prompt_line(prompt: &str) -> Result<String, Failure> {
    let tty = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty")
        .map_err(|e| Failure::local(format!("no terminal to prompt on: {e}")))?;
    let mut out: &File = &tty;
    out.write_all(prompt.as_bytes())?;
    out.flush()?;
    let mut line = String::new();
    BufReader::new(&tty).read_line(&mut line)?;
    Ok(line.trim().to_string())
}
