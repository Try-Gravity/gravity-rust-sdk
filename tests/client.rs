use gravity_ads::{AdRequest, Consent, Device, Gravity, Message, Placement, Role, User};
use httpmock::prelude::*;
use serde_json::json;

fn sample_request() -> AdRequest {
    AdRequest::new(
        "s",
        vec![
            Message::new(Role::User, "one"),
            Message::new(Role::Assistant, "two"),
            Message::new(Role::User, "three"),
        ],
        vec![Placement::new("below_response", "main")],
    )
}

#[test]
fn session_id_is_required() {
    let mut body = json!({
        "messages":[{"role":"user","content":"hello"}],
        "placements":[{"placement":"below_response","placement_id":"main"}]
    });
    assert!(serde_json::from_value::<AdRequest>(body.clone()).is_err());
    body["sessionId"] = json!("s");
    assert!(serde_json::from_value::<AdRequest>(body).is_ok());
}

#[tokio::test]
async fn sends_context_and_preserves_tracking() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(POST)
            .path("/ad")
            .header("authorization", "Bearer fake")
            .json_body(json!({
                "sdk":{"name":"gravity-ads","version": env!("CARGO_PKG_VERSION")},
                "messages":[
                    {"role":"assistant","content":"two"},
                    {"role":"user","content":"three"}
                ],
                "placements":[{"placement":"below_response","placement_id":"main"}],
                "sessionId":"s",
                "user":{"id":"anonymous"},
                "device":{},
                "testAd": true,
                "relevancy": 0.2,
                "supportsSpec": false,
                "supportsFrames": false,
                "consent":{"gpc": true}
            }));
        then.json_body(json!({
            "adText":"Example",
            "cta":"Learn more",
            "clickUrl":"https://example.org",
            "impUrl":"https://example.org/imp",
            "placement_id":"main",
            "campaignId":"camp-1",
            "custom":1
        }));
    });
    let client = Gravity::new("fake").unwrap().endpoint(server.url("/ad"));
    let mut request = sample_request();
    request.consent = Some(Consent {
        gpc: Some(true),
        ..Consent::default()
    });
    let ads = client.get_ads(request).await.unwrap();
    mock.assert();
    assert_eq!(ads[0].click_url.as_deref(), Some("https://example.org"));
    assert_eq!(ads[0].cta.as_deref(), Some("Learn more"));
    assert_eq!(ads[0].campaign_id.as_deref(), Some("camp-1"));
    assert_eq!(ads[0].extra["custom"], 1);
}

#[tokio::test]
async fn distinguishes_no_fill_from_errors() {
    for (status, body, expected) in [
        (202, "", Some(0)),
        (204, "", Some(0)),
        (401, "", None),
        (200, "broken", None),
        (200, r#"[{"adText":"ok"}]"#, Some(1)),
        (200, r#"{"ads":[{"adText":"ok"}]}"#, Some(1)),
    ] {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(POST).body_includes("\"testAd\":false");
            then.status(status).body(body);
        });
        let client = Gravity::new("fake")
            .unwrap()
            .production()
            .endpoint(server.url("/ad"));
        let result = client.get_ads(sample_request()).await;
        assert_eq!(result.ok().map(|ads| ads.len()), expected);
    }
}

#[tokio::test]
async fn proxy_client_sends_no_authorization_header() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(POST)
            .path("/ads")
            .header_missing("authorization");
        then.status(204);
    });
    let client = Gravity::via_proxy(&server.url("/ads")).unwrap();
    let ads = client.get_ads(sample_request()).await.unwrap();
    mock.assert();
    assert!(ads.is_empty());
}

#[tokio::test]
async fn production_strips_test_only_fields() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(POST)
            .body_includes("\"testAd\":false")
            .body_excludes("alwaysReturn")
            .body_excludes("adLayout");
        then.status(204);
    });
    let client = Gravity::new("fake")
        .unwrap()
        .production()
        .endpoint(server.url("/ad"));
    let mut request = sample_request();
    request.always_return = true;
    request.user = User::new("u1");
    request.device = Device {
        ip: Some("203.0.113.10".into()),
        device_type: Some("desktop".into()),
        os: Some("linux".into()),
        ..Device::default()
    };
    client.get_ads(request).await.unwrap();
    mock.assert();
}

#[test]
fn missing_api_key_is_an_error() {
    assert!(Gravity::new("  ").is_err());
}
