//! `model-service`: a brand's Model Service models or signing keys, with the
//! token `login --gateway-token` saved. The token never leaves the process.

use super::Failure;
use crate::ModelServiceArgs;
use idiot_store::store::gateway::{lookup, Listing, LookupError};

pub fn run(args: ModelServiceArgs) -> Result<(), Failure> {
    let kind = if args.kind == "models" {
        Listing::Models
    } else {
        Listing::SigningKeys
    };
    let token = std::fs::read_to_string(&args.token)
        .map_err(|e| Failure::local(format!("{}: {e}", args.token.display())))?;
    match lookup(kind, &args.brand, token.trim()) {
        Ok(rows) => {
            for (a, b) in rows {
                println!("{a}\t{b}");
            }
            Ok(())
        }
        Err(LookupError::Refused(m)) => Err(Failure {
            code: 2,
            message: format!("the Model Service refused the token{}", tail(&m)),
        }),
        Err(LookupError::NoModelService(m)) => Err(Failure {
            code: 4,
            message: format!("no Model Service for brand {}{}", args.brand, tail(&m)),
        }),
        Err(LookupError::Store(m)) => Err(Failure {
            code: 3,
            message: format!("Model Service error: {m}"),
        }),
    }
}

fn tail(m: &str) -> String {
    if m.is_empty() {
        String::new()
    } else {
        format!(" ({m})")
    }
}
