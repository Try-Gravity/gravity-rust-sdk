use crate::types::Ad;

/// Return `raw` when it is an http(s) URL with a host and no whitespace or
/// control characters. Otherwise `None`.
pub fn safe_http_url(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let parsed = reqwest::Url::parse(trimmed).ok()?;
    match parsed.scheme() {
        "https" | "http" if parsed.host_str().is_some() => Some(trimmed.to_string()),
        _ => None,
    }
}

/// Validated click URL for opening after a user click.
pub fn click_url(ad: &Ad) -> Option<String> {
    safe_http_url(ad.click_url.as_deref()).or_else(|| safe_http_url(ad.short_click_url.as_deref()))
}

/// Fire `imp_url` once the ad is visible. Never panics; returns `false` on
/// a missing/unsafe URL or a transport error.
///
/// Call this when the ad is shown, not when it is fetched.
pub async fn track_impression(ad: &Ad) -> bool {
    track_impression_url(ad.imp_url.as_deref()).await
}

/// Fire a validated impression URL.
pub async fn track_impression_url(imp_url: Option<&str>) -> bool {
    let Some(url) = safe_http_url(imp_url) else {
        return false;
    };
    let builder = reqwest::Client::builder();
    #[cfg(not(target_arch = "wasm32"))]
    let builder = builder
        .timeout(std::time::Duration::from_secs(2))
        .redirect(reqwest::redirect::Policy::none());
    let client = match builder.build() {
        Ok(client) => client,
        Err(_) => return false,
    };
    client.get(url).send().await.is_ok()
}

#[cfg(all(feature = "blocking", not(target_arch = "wasm32")))]
/// Blocking version of [`track_impression`].
pub fn track_impression_blocking(ad: &Ad) -> bool {
    let Some(url) = safe_http_url(ad.imp_url.as_deref()) else {
        return false;
    };
    let client = match reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(2))
        .redirect(reqwest::redirect::Policy::none())
        .build()
    {
        Ok(client) => client,
        Err(_) => return false,
    };
    client.get(url).send().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsafe_urls() {
        assert!(safe_http_url(Some("https://example.org/imp")).is_some());
        assert!(safe_http_url(Some("javascript:alert(1)")).is_none());
        assert!(safe_http_url(Some("https://example.org/foo bar")).is_none());
        assert!(safe_http_url(Some("")).is_none());
        assert!(safe_http_url(None).is_none());
    }
}
