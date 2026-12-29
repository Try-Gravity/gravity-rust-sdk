use crate::tracking::safe_http_url;
use crate::types::Ad;

/// How an inline text ad is hyperlinked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InlineLinkMode {
    /// Hyperlink only the brand name.
    Brand,
    /// Hyperlink the full ad sentence.
    Full,
}

/// Options for [`split_inline_ad`] and [`format_inline_ad`].
#[derive(Clone, Debug)]
pub struct InlineAdOptions {
    /// Include a disclosure label. Default true.
    pub show_label: bool,
    /// Disclosure label text. Default `Sponsored`.
    pub label_text: String,
    /// Prefer `short_click_url` when present.
    pub use_short_url: bool,
    /// Override the ad's inline link mode.
    pub link_mode: Option<InlineLinkMode>,
}

impl Default for InlineAdOptions {
    fn default() -> Self {
        Self {
            show_label: true,
            label_text: "Sponsored".into(),
            use_short_url: false,
            link_mode: None,
        }
    }
}

/// Segments of an inline text ad.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlineAdParts {
    /// Text before the hyperlink.
    pub before: String,
    /// Hyperlinked text.
    pub link_text: String,
    /// Text after the hyperlink.
    pub after: String,
    /// Validated click URL, if any.
    pub url: Option<String>,
    /// Disclosure label, if enabled.
    pub label: Option<String>,
}

fn normalize_link_mode(raw: Option<&str>) -> Option<InlineLinkMode> {
    match raw?.trim().to_ascii_lowercase().as_str() {
        "brand" => Some(InlineLinkMode::Brand),
        "full" => Some(InlineLinkMode::Full),
        _ => None,
    }
}

fn is_word_char(ch: char) -> bool {
    ch == '_' || ch.is_alphanumeric()
}

fn lowercase_chars(value: &str) -> impl Iterator<Item = char> + '_ {
    value.chars().flat_map(char::to_lowercase)
}

fn find_brand_match(text: &str, brand: &str) -> Option<(usize, usize)> {
    let brand_lower: Vec<char> = lowercase_chars(brand).collect();
    if brand_lower.is_empty() {
        return None;
    }
    // Match on the original string. Unicode lowercasing can change byte
    // length (`İ` -> `i̇`), so offsets from a lowercased copy are unsafe.
    let bounds: Vec<usize> = text
        .char_indices()
        .map(|(index, _)| index)
        .chain(std::iter::once(text.len()))
        .collect();
    for start_idx in 0..bounds.len().saturating_sub(1) {
        let start = bounds[start_idx];
        let mut matched = 0;
        let mut end_idx = start_idx;
        let mut failed = false;
        while matched < brand_lower.len() && end_idx + 1 < bounds.len() {
            let slice = &text[bounds[end_idx]..bounds[end_idx + 1]];
            for ch in lowercase_chars(slice) {
                if matched >= brand_lower.len() || ch != brand_lower[matched] {
                    failed = true;
                    break;
                }
                matched += 1;
            }
            if failed {
                break;
            }
            end_idx += 1;
        }
        if failed || matched != brand_lower.len() {
            continue;
        }
        let end = bounds[end_idx];
        let prev_ok = text[..start]
            .chars()
            .next_back()
            .map(|c| !is_word_char(c))
            .unwrap_or(true);
        let next_ok = text[end..]
            .chars()
            .next()
            .map(|c| !is_word_char(c))
            .unwrap_or(true);
        if prev_ok && next_ok {
            return Some((start, end));
        }
    }
    None
}

fn escape_markdown_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if matches!(ch, '\\' | '`' | '[' | ']' | '<') {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

fn escape_markdown_label(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if matches!(ch, '\\' | '`' | '[' | ']' | '<' | '*' | '_') {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

/// Split an ad into inline segments so a custom renderer can hyperlink the brand.
pub fn split_inline_ad(ad: &Ad, options: &InlineAdOptions) -> Option<InlineAdParts> {
    let text = ad.ad_text.as_deref()?.trim();
    if text.is_empty() {
        return None;
    }
    let raw_url = if options.use_short_url {
        ad.short_click_url.as_deref().or(ad.click_url.as_deref())
    } else {
        ad.click_url.as_deref().or(ad.short_click_url.as_deref())
    };
    let url = safe_http_url(raw_url);
    let label = if options.show_label {
        let trimmed = options.label_text.trim();
        Some(if trimmed.is_empty() {
            "Sponsored".into()
        } else {
            trimmed.to_string()
        })
    } else {
        None
    };
    let mode = options
        .link_mode
        .or_else(|| normalize_link_mode(ad.inline_link_mode.as_deref()))
        .unwrap_or(InlineLinkMode::Brand);

    if mode == InlineLinkMode::Full {
        return Some(InlineAdParts {
            before: String::new(),
            link_text: text.to_string(),
            after: String::new(),
            url,
            label,
        });
    }

    let brand = ad.brand_name.as_deref().unwrap_or("").trim();
    if !brand.is_empty() {
        if let Some((start, end)) = find_brand_match(text, brand) {
            return Some(InlineAdParts {
                before: text[..start].to_string(),
                link_text: text[start..end].to_string(),
                after: text[end..].to_string(),
                url,
                label,
            });
        }
        return Some(InlineAdParts {
            before: String::new(),
            link_text: brand.to_string(),
            after: format!(": {text}"),
            url,
            label,
        });
    }

    Some(InlineAdParts {
        before: String::new(),
        link_text: text.to_string(),
        after: String::new(),
        url,
        label,
    })
}

/// Format an ad as a Markdown or plain-text inline sentence with a disclosure label.
pub fn format_inline_ad(ad: &Ad, options: &InlineAdOptions, markdown: bool) -> String {
    let Some(parts) = split_inline_ad(ad, options) else {
        return String::new();
    };
    let mut body = if markdown {
        let linked = if let Some(url) = &parts.url {
            format!(
                "[{}]({})",
                escape_markdown_text(&parts.link_text),
                url.replace('(', "%28").replace(')', "%29")
            )
        } else {
            escape_markdown_text(&parts.link_text)
        };
        format!(
            "{}{}{}",
            escape_markdown_text(&parts.before),
            linked,
            escape_markdown_text(&parts.after)
        )
    } else {
        let mut plain = format!("{}{}{}", parts.before, parts.link_text, parts.after);
        if let Some(url) = &parts.url {
            plain = format!("{plain} ({url})");
        }
        plain
    };
    if let Some(label) = parts.label {
        if markdown {
            body = format!("{body} *({})*", escape_markdown_label(&label));
        } else {
            body = format!("{body} ({label})");
        }
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Ad {
        Ad {
            ad_text: Some("Try Acme databases for faster queries.".into()),
            brand_name: Some("Acme".into()),
            click_url: Some("https://example.org/click".into()),
            ..Ad::default()
        }
    }

    #[test]
    fn formats_brand_link_and_label() {
        let text = format_inline_ad(&sample(), &InlineAdOptions::default(), true);
        assert_eq!(
            text,
            "Try [Acme](https://example.org/click) databases for faster queries. *(Sponsored)*"
        );
    }

    #[test]
    fn unicode_lowercasing_does_not_panic() {
        let ad = Ad {
            ad_text: Some("İstanbul: Acme’yi deneyin.".into()),
            brand_name: Some("Acme".into()),
            click_url: Some("https://example.org/click".into()),
            ..Ad::default()
        };
        let text = format_inline_ad(&ad, &InlineAdOptions::default(), true);
        assert!(text.contains("[Acme](https://example.org/click)"));
        assert!(text.contains("İstanbul"));
    }
}
