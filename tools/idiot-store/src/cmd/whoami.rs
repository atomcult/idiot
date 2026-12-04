use super::Failure;
use crate::WhoamiArgs;
use idiot_store::store::whoami::whoami;

pub fn run(args: WhoamiArgs) -> Result<(), Failure> {
    let credential = idiot_store::store::credential::resolve(args.file.as_deref())
        .map_err(Failure::local)?
        .ok_or_else(|| Failure::local("UBUNTU_STORE_AUTH is not set (or use --file)"))?;
    // the account's own words (display name, email) among them
    print!(
        "{}",
        idiot_ui::show_controls(&whoami(&credential)?.report())
    );
    Ok(())
}
