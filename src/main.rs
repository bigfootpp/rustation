mod authenticator;
mod consts;
mod utils;

use anyhow::Result;
use authenticator::Authenticator;

#[tokio::main]
async fn main() -> Result<()> {
    // let auth = Authenticator::from_npsso("").await?;

    Ok(())
}
