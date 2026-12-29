//! Request a test ad from a Tokio server.
//!
//! ```bash
//! GRAVITY_API_KEY=... cargo run --example server
//! ```
//!
//! This example talks to the Gravity API. Do not run it from CI.

use gravity_ads::{AdRequest, Gravity, Message, Placement, Role, User};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gravity = Gravity::from_env()?;
    let ads = gravity
        .get_ads(AdRequest {
            user: User::new("example-user"),
            ..AdRequest::new(
                "example-session",
                vec![Message::new(Role::User, "Compare cloud databases")],
                vec![Placement::new("below_response", "main")],
            )
        })
        .await?;
    match ads.first() {
        Some(ad) => println!("{}", ad.ad_text.as_deref().unwrap_or("(empty ad)")),
        None => println!("no fill"),
    }
    Ok(())
}
