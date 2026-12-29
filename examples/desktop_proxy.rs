//! Desktop apps call a publisher backend instead of embedding the API key.
//!
//! ```bash
//! cargo run --example desktop_proxy
//! ```

use gravity_ads::{AdRequest, Gravity, Message, Placement, Role};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gravity = Gravity::via_proxy("https://your-app.example/api/ads")?;
    let request = AdRequest::new(
        "desktop-session",
        vec![Message::new(Role::User, "Best laptop for Rust development")],
        vec![Placement::new("below_response", "chat")],
    );
    match gravity.get_ads(request).await {
        Ok(ads) => println!("{} ad(s)", ads.len()),
        Err(err) => eprintln!("ad request failed: {err}"),
    }
    Ok(())
}
