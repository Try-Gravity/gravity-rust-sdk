#![doc = include_str!("../README.md")]
#![deny(missing_docs)]

//! Gravity publisher SDK for Rust.

mod client;
mod error;
mod hash;
mod inline;
mod messages;
mod tracking;
mod types;

#[cfg(all(feature = "blocking", not(target_arch = "wasm32")))]
pub use client::BlockingGravity;
pub use client::{Gravity, DEFAULT_API_URL};
pub use error::Error;
pub use hash::{hash_pii, HashedIdentity};
pub use inline::{
    format_inline_ad, split_inline_ad, InlineAdOptions, InlineAdParts, InlineLinkMode,
};
pub use messages::last_conversational_messages;
#[cfg(all(feature = "blocking", not(target_arch = "wasm32")))]
pub use tracking::track_impression_blocking;
pub use tracking::{click_url, safe_http_url, track_impression, track_impression_url};
pub use types::{
    ad_for_placement, Ad, AdLayout, AdRequest, Consent, Device, Message, ModelUsage, Placement,
    PlacementSelection, Role, TestAdFormat, User, PLACEMENTS,
};
