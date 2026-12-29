use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Conversation role sent as ad context.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// End user.
    User,
    /// Assistant reply.
    Assistant,
    /// Gemini alias for [`Role::Assistant`].
    Model,
    /// System prompt.
    System,
    /// Developer instruction.
    Developer,
}

/// One conversational turn.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    /// Who produced the turn.
    pub role: Role,
    /// Turn text.
    pub content: String,
}

impl Message {
    /// Build a message.
    pub fn new(role: Role, content: impl Into<String>) -> Self {
        Self {
            role,
            content: content.into(),
        }
    }
}

/// Known placement labels accepted by `POST /api/v1/ad`.
pub const PLACEMENTS: &[&str] = &[
    "above_response",
    "below_response",
    "inline_response",
    "left_response",
    "right_response",
    "search_result",
    "center_page",
    "top_page",
    "bottom_page",
    "left_page",
    "right_page",
    "group_chat",
    "search_suggest",
];

/// One ad slot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    /// Placement label, for example `below_response`.
    pub placement: String,
    /// Publisher slot id returned on the matching ad.
    pub placement_id: String,
    /// Optional cap on generated ad text length (50–5000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_ad_text_chars: Option<u32>,
    /// Optional cap on generated headline length (25–200).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_headline_chars: Option<u32>,
    /// True only when this slot can insert a prompt action.
    #[serde(
        default,
        rename = "supportsPromptAction",
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub supports_prompt_action: bool,
    /// True only when this slot can connect an MCP server from an ad.
    #[serde(
        default,
        rename = "supportsMcpConnect",
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub supports_mcp_connect: bool,
    /// Optional unit hints for this slot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub units: Option<Vec<String>>,
    /// Additional placement fields forwarded as-is.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Placement {
    /// Build a placement with the required label and slot id.
    pub fn new(placement: impl Into<String>, placement_id: impl Into<String>) -> Self {
        Self {
            placement: placement.into(),
            placement_id: placement_id.into(),
            max_ad_text_chars: None,
            max_headline_chars: None,
            supports_prompt_action: false,
            supports_mcp_connect: false,
            units: None,
            extra: Map::new(),
        }
    }
}

/// End-user identity and targeting fields.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct User {
    /// Pseudonymous publisher user id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Alias some publishers use for [`User::id`].
    #[serde(default, rename = "userId", skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Optional gender targeting value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gender: Option<String>,
    /// Optional age range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<String>,
    /// Optional interest keywords.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keywords: Option<String>,
    /// SHA-256 of the normalized email. Prefer [`crate::hash_pii`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hashed_email: Option<String>,
    /// SHA-256 of the normalized phone. Prefer [`crate::hash_pii`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hashed_phone: Option<String>,
    /// Additional user fields forwarded as-is.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl User {
    /// Build a user with a pseudonymous id.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: Some(id.into()),
            ..Self::default()
        }
    }
}

/// Device and location signals.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Device {
    /// End-user IP from a trusted proxy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    /// User-agent string. Optional for native apps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ua: Option<String>,
    /// ISO country code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Operating system category or free-text OS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os: Option<String>,
    /// `desktop`, `mobile`, or `tablet`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_type: Option<String>,
    /// IANA timezone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// BCP 47 locale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// App bundle id or package name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle: Option<String>,
    /// Additional device fields forwarded as-is.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Device {
    /// Desktop device with `device_type` set.
    pub fn desktop() -> Self {
        Self {
            device_type: Some("desktop".into()),
            ..Self::default()
        }
    }
}

/// Privacy signals from the publisher CMP.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Consent {
    /// True when GDPR applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gdpr_applies: Option<bool>,
    /// IAB TCF v2 consent string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tcf_string: Option<String>,
    /// IAB US Privacy string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub us_privacy: Option<String>,
    /// IAB GPP string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpp: Option<String>,
    /// Applicable GPP section ids.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpp_sid: Option<Vec<i32>>,
    /// Global Privacy Control.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpc: Option<bool>,
    /// Zero data retention.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zdr: Option<bool>,
}

/// Model usage for the reply this ad accompanies. Never used for targeting.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelUsage {
    /// Model that produced the reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Prompt tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_tokens: Option<u64>,
    /// Completion tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<u64>,
    /// Known cost in USD.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
}

/// How the engine fills declared placements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlacementSelection {
    /// Fill every declared placement.
    All,
    /// Let the engine pick the best subset.
    Auto,
}

/// Test-only image layout preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdLayout {
    /// Image on the left.
    ImageLeft,
    /// Image on the right.
    ImageRight,
    /// Image on top.
    ImageTop,
}

/// Test-only ad format preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TestAdFormat {
    /// Sample image ad.
    Image,
    /// Sample iframe creative.
    Iframe,
    /// Sample prompt action.
    Action,
    /// Sample MCP connect payload.
    McpConnect,
}

/// Publisher request for `POST /api/v1/ad`.
///
/// `session_id` is required. The client sends only the last two conversational
/// messages.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdRequest {
    /// Conversation context.
    pub messages: Vec<Message>,
    /// Slots to fill.
    pub placements: Vec<Placement>,
    /// Chat or conversation session id.
    pub session_id: String,
    /// End-user identity.
    #[serde(default)]
    pub user: User,
    /// Device and location signals.
    #[serde(default)]
    pub device: Device,
    /// CMP consent signals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consent: Option<Consent>,
    /// Topics to exclude from matching.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excluded_topics: Vec<String>,
    /// Usage of the reply this ad accompanies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<ModelUsage>,
    /// Root unit selection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub units: Option<Vec<String>>,
    /// Placement fill mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement_selection: Option<PlacementSelection>,
    /// Maximum placements to fill when selection is auto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_filled_placements: Option<u32>,
    /// Test-only: ask for a default ad instead of a no-fill. Ignored in production.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub always_return: bool,
    /// Test-only layout preview. Ignored in production.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ad_layout: Option<AdLayout>,
    /// Test-only format preview. Ignored in production.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_ad_format: Option<TestAdFormat>,
}

impl AdRequest {
    /// Build a request with the required session, messages, and placements.
    pub fn new(
        session_id: impl Into<String>,
        messages: Vec<Message>,
        placements: Vec<Placement>,
    ) -> Self {
        Self {
            messages,
            placements,
            session_id: session_id.into(),
            user: User::default(),
            device: Device::default(),
            consent: None,
            excluded_topics: Vec::new(),
            usage: None,
            units: None,
            placement_selection: None,
            max_filled_placements: None,
            always_return: false,
            ad_layout: None,
            test_ad_format: None,
        }
    }

    /// Attach end-user identity.
    pub fn with_user(mut self, user: User) -> Self {
        self.user = user;
        self
    }

    /// Attach device and location signals.
    pub fn with_device(mut self, device: Device) -> Self {
        self.device = device;
        self
    }

    /// Attach CMP consent signals.
    pub fn with_consent(mut self, consent: Consent) -> Self {
        self.consent = Some(consent);
        self
    }
}

/// One ad returned by the Gravity API.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ad {
    /// Ad copy.
    #[serde(default)]
    pub ad_text: Option<String>,
    /// Headline.
    #[serde(default)]
    pub title: Option<String>,
    /// Call to action.
    #[serde(default)]
    pub cta: Option<String>,
    /// Advertiser name.
    #[serde(default)]
    pub brand_name: Option<String>,
    /// Landing page URL.
    #[serde(default)]
    pub url: Option<String>,
    /// Favicon URL.
    #[serde(default)]
    pub favicon: Option<String>,
    /// Campaign image URL.
    #[serde(default)]
    pub brand_image: Option<String>,
    /// Click tracking URL.
    #[serde(default)]
    pub click_url: Option<String>,
    /// Compact click URL for plain-text surfaces.
    #[serde(default)]
    pub short_click_url: Option<String>,
    /// Impression tracking URL. Fire when the ad is visible.
    #[serde(default)]
    pub imp_url: Option<String>,
    /// Inline hyperlink mode: `brand` or `full`.
    #[serde(default)]
    pub inline_link_mode: Option<String>,
    /// Placement label this ad filled.
    #[serde(default)]
    pub placement: Option<String>,
    /// Publisher slot id.
    #[serde(default, rename = "placement_id")]
    pub placement_id: Option<String>,
    /// Campaign identifier.
    #[serde(default)]
    pub campaign_id: Option<String>,
    /// True when the click carries an app deeplink.
    #[serde(default)]
    pub has_deeplink: Option<bool>,
    /// Additional response fields, including renderer payloads.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Return the ad for `placement_id`, if the engine filled that slot.
pub fn ad_for_placement<'a>(ads: &'a [Ad], placement_id: &str) -> Option<&'a Ad> {
    if placement_id.is_empty() {
        return None;
    }
    ads.iter()
        .find(|ad| ad.placement_id.as_deref() == Some(placement_id))
}
