# Gravity Ads for Rust

Publisher SDK for requesting [Gravity](https://trygravity.ai) ads from native Rust
servers, desktop apps, and `wasm32` clients. The crate returns typed ads for a
custom renderer. It does not draw UI.

This repository is the public source for the `gravity-ads` crate. Depend on a
git tag until the crate is published on crates.io:

```toml
[dependencies]
gravity-ads = { git = "https://github.com/Try-Gravity/gravity-rust-sdk", tag = "v0.1.0" }
```

The crate is also kept ready for a later crates.io release (`cargo package`
succeeds from this tree). Do not use `cargo add gravity-ads` until that publish
happens.

## Server

Keep `GRAVITY_API_KEY` on your server. Construct the client once, then reuse it.
Requests default to test ads. Call `.production()` only when you are ready to
serve live traffic.

```rust,no_run
use gravity_ads::{AdRequest, Gravity, Message, Placement, Role, User};

# async fn run() -> Result<(), Box<dyn std::error::Error>> {
let gravity = Gravity::from_env()?;
let ads = gravity
    .get_ads(
        AdRequest::new(
            "session-123",
            vec![Message::new(Role::User, "Compare cloud databases")],
            vec![Placement::new("below_response", "main")],
        )
        .with_user(User::new("user-42")),
    )
    .await?;
# let _ = ads;
# Ok(())
# }
```

`AdRequest` helpers such as `with_user` are ordinary field updates:

```rust,ignore
let mut request = AdRequest::new(session_id, messages, placements);
request.user = User::new("user-42");
request.device.ip = Some(client_ip);
request.device.ua = Some(user_agent);
request.consent = Some(Consent { gpc: Some(true), ..Consent::default() });
```

The client sends the last two conversational messages (`user`, `assistant`,
`model`, `system`, `developer`). Set `user.id` to a pseudonymous identifier,
`device.ip` from a trusted proxy, and `consent.gpc` when the user asserts Global
Privacy Control. On no fill (HTTP 202/204) the client returns an empty list.

Custom renderers should leave spec and frame support off, which is the default.
Call `.supports_spec(true)` only if you paint `renderer_spec`.

## Desktop apps

Do not embed the publisher key in a desktop binary. Run a small backend that
holds `GRAVITY_API_KEY`, then call it from the app:

```rust,ignore
let gravity = Gravity::via_proxy("https://your-app.example/api/ads")?;
let ads = gravity.get_ads(request).await?;
```

Enable the `blocking` feature when the desktop runtime has no async executor:

```toml
gravity-ads = { git = "https://github.com/Try-Gravity/gravity-rust-sdk", tag = "v0.1.0", features = ["blocking"] }
```

```rust,ignore
let gravity = gravity_ads::BlockingGravity::via_proxy("https://your-app.example/api/ads")?;
let ads = gravity.get_ads(request)?;
```

## Browser (`wasm32-unknown-unknown`)

```rust,ignore
let gravity = Gravity::via_proxy("https://your-app.example/api/ads")?;
let ads = gravity.get_ads(request).await?;
```

Your same-origin POST route should authenticate and rate-limit the caller,
deserialize `AdRequest`, enforce allowed placements, replace user and device
data with trusted context, and honor consent. Call the server client above and
return the ads as JSON. Never embed the key in WASM.

## Rendering and tracking

Label ads as sponsored and render `ad_text` as text, not HTML. Fire `imp_url`
once when the ad is visible, not when it is fetched. Open `click_url` only on a
user click, after `safe_http_url` validation.

```rust,ignore
use gravity_ads::{click_url, format_inline_ad, track_impression, InlineAdOptions};

if let Some(ad) = ads.first() {
    let line = format_inline_ad(ad, &InlineAdOptions::default(), true);
    let _ = track_impression(ad).await;
    if let Some(url) = click_url(ad) {
        // open `url` only after a click
    }
}
```

`hash_pii` SHA-256 hashes email and phone with the same normalization as the
Python and JavaScript SDKs. Additional response fields are in `Ad::extra`.
