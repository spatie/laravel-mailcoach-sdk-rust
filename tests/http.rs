//! HTTP contract tests use only synthetic responses from loopback servers.

use std::time::Duration;

use serde_json::{Value, json};
use spatie_mailcoach_sdk::{
    ApiErrorKind, Campaign, ConfigError, CreateCampaign, CreateSubscriber, Error, ListOptions,
    Mailcoach, Page,
};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, header, method, path, query_param},
};

fn campaign(uuid: &str, name: &str) -> Value {
    json!({"uuid": uuid, "name": name, "status": "sent", "created_at": "2026-11-20T12:30:00Z", "sent_at": "2026-11-21T12:00:00Z"})
}

fn subscriber() -> Value {
    json!({"uuid":"subscriber-1", "email_list_uuid":"list-1", "email":"reader+rust@example.com", "subscribed_at":null, "unsubscribed_at":null, "tags":[]})
}

fn page(data: &[Value], number: u64, next: Option<&str>) -> Value {
    json!({"data":data, "links":{"first":null,"last":null,"prev":null,"next":next}, "meta":{"current_page":number,"total":3,"per_page":2,"last_page":2}})
}

#[tokio::test]
async fn creates_registration_subscriber_with_json_and_without_skipping_confirmation() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/mailcoach/api/email-lists/list-1/subscribers"))
        .and(header("authorization", "Bearer fixture-token"))
        .and(header("accept", "application/json"))
        .and(header("content-type", "application/json"))
        .and(body_json(json!({"email":"reader+rust@example.com"})))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"data":subscriber()})))
        .expect(1)
        .mount(&server)
        .await;
    let client = Mailcoach::new("fixture-token", &format!("{}/mailcoach/", server.uri())).unwrap();

    let result = client
        .create_subscriber("list-1", &CreateSubscriber::new("reader+rust@example.com"))
        .await
        .unwrap();

    assert_eq!(result.uuid, "subscriber-1");
    assert_eq!(result.email, "reader+rust@example.com");
    assert!(!result.is_subscribed());
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn serializes_explicit_subscriber_attributes() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/email-lists/list-1/subscribers"))
        .and(body_json(json!({"email":"reader+rust@example.com", "first_name":"Rust", "tags":["reader"], "extra_attributes":{"source":"blog"}, "skip_confirmation":false, "strict":true})))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"data":subscriber()})))
        .expect(1).mount(&server).await;
    let client = Mailcoach::new("fixture-token", &format!("{}/api/", server.uri())).unwrap();
    let request = CreateSubscriber {
        first_name: Some("Rust".into()),
        tags: vec!["reader".into()],
        extra_attributes: [("source".into(), json!("blog"))].into(),
        skip_confirmation: Some(false),
        strict: Some(true),
        ..CreateSubscriber::new("reader+rust@example.com")
    };

    assert_eq!(
        client
            .create_subscriber("list-1", &request)
            .await
            .unwrap()
            .uuid,
        "subscriber-1"
    );
}

#[tokio::test]
async fn walks_all_campaign_pages_and_fetches_full_details() {
    let server = MockServer::start().await;
    let next = format!(
        "{}/api/campaigns?page=2&filter%5Bstatus%5D=sent&sort=-sent",
        server.uri()
    );
    Mock::given(method("GET"))
        .and(path("/api/campaigns"))
        .and(query_param("filter[status]", "sent"))
        .and(query_param("sort", "-sent"))
        .and(query_param("per_page", "2"))
        .and(query_param("page", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(page(
            &[
                campaign("other", "Other newsletter"),
                campaign("first", "freek.dev newsletter #12"),
            ],
            1,
            Some(&next),
        )))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/campaigns"))
        .and(query_param("page", "2"))
        .and(query_param("filter[status]", "sent"))
        .and(query_param("sort", "-sent"))
        .respond_with(ResponseTemplate::new(200).set_body_json(page(
            &[campaign("older", "freek.dev newsletter #11")],
            2,
            None,
        )))
        .expect(1)
        .mount(&server)
        .await;
    let mut details = campaign("older", "freek.dev newsletter #11");
    details["webview_html"] = json!("<h1>Newsletter archive</h1>");
    details["open_rate"] = json!(37.25);
    Mock::given(method("GET"))
        .and(path("/api/campaigns/older"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":details})))
        .expect(1)
        .mount(&server)
        .await;
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();
    let options = ListOptions::default()
        .page(1)
        .per_page(2)
        .sort("-sent")
        .filter("status", "draft")
        .filter("status", "sent");

    let first = client.campaigns(&options).await.unwrap();
    assert_eq!(
        first
            .data
            .iter()
            .map(|item| item.uuid.as_str())
            .collect::<Vec<_>>(),
        ["other", "first"]
    );
    assert_eq!((first.meta.current_page, first.meta.total), (1, 3));
    let second = client.next_page(&first).await.unwrap().unwrap();
    assert_eq!(second.data[0].uuid, "older");
    assert_eq!(second.meta.current_page, 2);
    assert!(client.next_page(&second).await.unwrap().is_none());
    let details = client.campaign(&second.data[0].uuid).await.unwrap();
    assert_eq!(
        details.webview_html.as_deref(),
        Some("<h1>Newsletter archive</h1>")
    );
    assert_eq!(details.extra["open_rate"], json!(37.25));
    assert_eq!(server.received_requests().await.unwrap().len(), 3);
}

#[tokio::test]
async fn creates_a_draft_with_markdown_template_fields_and_sender() {
    let server = MockServer::start().await;
    let mut draft = campaign("new", "freek.dev newsletter #13");
    draft["status"] = json!("draft");
    draft["sent_at"] = Value::Null;
    Mock::given(method("POST")).and(path("/api/campaigns"))
        .and(body_json(json!({"name":"freek.dev newsletter #13", "email_list_uuid":"list-1", "subject":"Edition 13", "from_email":"writer@example.com", "from_name":"Writer", "template_uuid":"template-1", "fields":{"title":"Edition 13", "content":"# Hello\n\nRust & email."}})))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"data":draft})))
        .expect(1).mount(&server).await;
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();
    let request = CreateCampaign {
        subject: Some("Edition 13".into()),
        from_email: Some("writer@example.com".into()),
        from_name: Some("Writer".into()),
        template_uuid: Some("template-1".into()),
        fields: [
            ("title".into(), json!("Edition 13")),
            ("content".into(), json!("# Hello\n\nRust & email.")),
        ]
        .into(),
        ..CreateCampaign::new("freek.dev newsletter #13", "list-1")
    };

    let result = client.create_campaign(&request).await.unwrap();

    assert_eq!(result.uuid, "new");
    assert_eq!(result.status, "draft");
    assert!(result.sent_at.is_none());
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn finds_email_without_double_encoding_and_distinguishes_absence() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/email-lists/list-1/subscribers"))
        .and(query_param("filter[email]", "reader+rust@example.com"))
        .respond_with(ResponseTemplate::new(200).set_body_json(page(&[subscriber()], 1, None)))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/email-lists/list-1/subscribers"))
        .and(query_param("filter[email]", "missing@example.com"))
        .respond_with(ResponseTemplate::new(200).set_body_json(page(&[], 1, None)))
        .expect(1)
        .mount(&server)
        .await;
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();

    assert_eq!(
        client
            .find_by_email("list-1", "reader+rust@example.com")
            .await
            .unwrap()
            .unwrap()
            .uuid,
        "subscriber-1"
    );
    assert!(
        client
            .find_by_email("list-1", "missing@example.com")
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn subscriber_actions_use_real_http_and_accept_empty_success() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/subscribers/subscriber-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":subscriber()})))
        .expect(1)
        .mount(&server)
        .await;
    for action in ["unsubscribe", "resubscribe"] {
        Mock::given(method("POST"))
            .and(path(format!("/api/subscribers/subscriber-1/{action}")))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;
    }
    for verb in ["POST", "DELETE"] {
        Mock::given(method(verb))
            .and(path("/api/subscribers/subscriber-1/tags"))
            .and(body_json(json!({"tags":["reader","rust"]})))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;
    }
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();

    assert_eq!(
        client.subscriber("subscriber-1").await.unwrap().uuid,
        "subscriber-1"
    );
    client.unsubscribe_subscriber("subscriber-1").await.unwrap();
    client.resubscribe_subscriber("subscriber-1").await.unwrap();
    client
        .add_subscriber_tags("subscriber-1", &["reader", "rust"])
        .await
        .unwrap();
    client
        .remove_subscriber_tags("subscriber-1", &["reader", "rust"])
        .await
        .unwrap();
    assert_eq!(server.received_requests().await.unwrap().len(), 5);
}

#[tokio::test]
async fn preserves_validation_details_and_never_retries_a_write() {
    let server = MockServer::start().await;
    let body = json!({"message":"Invalid email", "errors":{"email":["Not a valid email address"]}});
    Mock::given(method("POST"))
        .and(path("/api/email-lists/list-1/subscribers"))
        .respond_with(ResponseTemplate::new(422).set_body_json(&body))
        .expect(1)
        .mount(&server)
        .await;
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();

    let Error::Api(error) = client
        .create_subscriber("list-1", &CreateSubscriber::new("invalid"))
        .await
        .unwrap_err()
    else {
        panic!("expected API error")
    };

    assert_eq!(error.kind, ApiErrorKind::Validation);
    assert_eq!(error.status, 422);
    assert_eq!(error.message.as_deref(), Some("Invalid email"));
    assert_eq!(error.errors["email"], ["Not a valid email address"]);
    assert_eq!(serde_json::from_slice::<Value>(&error.body).unwrap(), body);
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn classifies_http_errors_even_when_the_body_is_not_json() {
    let server = MockServer::start().await;
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();
    for (status, kind) in [
        (400, ApiErrorKind::Rejected),
        (401, ApiErrorKind::Unauthorized),
        (403, ApiErrorKind::Forbidden),
        (404, ApiErrorKind::NotFound),
        (429, ApiErrorKind::RateLimited),
        (503, ApiErrorKind::Server),
    ] {
        Mock::given(method("GET"))
            .and(path(format!("/api/campaigns/{status}")))
            .respond_with(
                ResponseTemplate::new(status)
                    .insert_header("Retry-After", "Wed, 02 Dec 2026 12:00:00 GMT")
                    .set_body_string("<h1>Failure</h1>"),
            )
            .expect(1)
            .mount(&server)
            .await;

        let Error::Api(error) = client.campaign(&status.to_string()).await.unwrap_err() else {
            panic!("expected API error")
        };

        assert_eq!((error.status, error.kind), (status, kind));
        assert_eq!(error.body, b"<h1>Failure</h1>");
        assert_eq!(
            error.retry_after.as_deref(),
            Some("Wed, 02 Dec 2026 12:00:00 GMT")
        );
    }
}

#[tokio::test]
async fn rate_limit_preserves_seconds_and_missing_retry_after() {
    let server = MockServer::start().await;
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();
    for (uuid, retry_after) in [("seconds", Some("45")), ("missing", None)] {
        let mut response = ResponseTemplate::new(429);
        if let Some(value) = retry_after {
            response = response.insert_header("Retry-After", value);
        }
        Mock::given(path(format!("/api/campaigns/{uuid}")))
            .respond_with(response)
            .expect(1)
            .mount(&server)
            .await;
        let Error::Api(error) = client.campaign(uuid).await.unwrap_err() else {
            panic!("expected API error")
        };
        assert_eq!(error.retry_after.as_deref(), retry_after);
    }
}

#[tokio::test]
async fn rejects_malformed_success_instead_of_returning_an_empty_resource() {
    let server = MockServer::start().await;
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();
    for (uuid, body) in [
        ("html", "<h1>Not JSON</h1>"),
        ("missing-data", "{}"),
        ("missing-fields", "{\"data\":{}}"),
        ("empty", ""),
    ] {
        Mock::given(path(format!("/api/campaigns/{uuid}")))
            .respond_with(ResponseTemplate::new(200).set_body_string(body))
            .expect(1)
            .mount(&server)
            .await;
        assert!(
            matches!(client.campaign(uuid).await, Err(Error::Decode(_))),
            "body: {body}"
        );
    }
}

#[tokio::test]
async fn rejects_foreign_and_outside_api_pagination_before_sending_credentials() {
    let server = MockServer::start().await;
    let foreign = MockServer::start().await;
    let client =
        Mailcoach::new("fixture-token", &format!("{}/mailcoach/api", server.uri())).unwrap();
    for link in [
        format!("{}/mailcoach/api/campaigns?page=2", foreign.uri()),
        format!("{}/mailcoach/api-evil/campaigns", server.uri()),
        format!("{}/mailcoach/api/../admin", server.uri()),
        "https://user:secret@example.com/api/campaigns".into(),
    ] {
        let page: Page<Campaign> = serde_json::from_value(page(&[], 1, Some(&link))).unwrap();
        assert!(matches!(
            client.next_page(&page).await,
            Err(Error::InvalidApiUrl)
        ));
    }
    assert!(server.received_requests().await.unwrap().is_empty());
    assert!(foreign.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn accepts_root_relative_and_api_relative_pagination_links() {
    let server = MockServer::start().await;
    let client =
        Mailcoach::new("fixture-token", &format!("{}/mailcoach/api", server.uri())).unwrap();
    Mock::given(path("/mailcoach/api/campaigns"))
        .and(query_param("page", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(page(
            &[campaign("next", "Next")],
            2,
            None,
        )))
        .expect(2)
        .mount(&server)
        .await;
    for link in ["/mailcoach/api/campaigns?page=2", "campaigns?page=2"] {
        let page: Page<Campaign> = serde_json::from_value(page(&[], 1, Some(link))).unwrap();
        assert_eq!(
            client.next_page(&page).await.unwrap().unwrap().data[0].uuid,
            "next"
        );
    }
}

#[tokio::test]
async fn refuses_redirects_and_does_not_contact_the_target() {
    let server = MockServer::start().await;
    let target = MockServer::start().await;
    Mock::given(path("/api/campaigns/redirect"))
        .respond_with(
            ResponseTemplate::new(302)
                .insert_header("Location", format!("{}/api/campaigns/leaked", target.uri())),
        )
        .expect(1)
        .mount(&server)
        .await;
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();

    let Error::Api(error) = client.campaign("redirect").await.unwrap_err() else {
        panic!("expected API error")
    };

    assert_eq!(
        (error.status, error.kind),
        (302, ApiErrorKind::UnexpectedStatus)
    );
    assert!(target.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn reports_transport_timeouts() {
    let server = MockServer::start().await;
    Mock::given(path("/api/campaigns/slow"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(1)))
        .mount(&server)
        .await;
    let client =
        Mailcoach::with_timeout("fixture-token", &server.uri(), Duration::from_millis(50)).unwrap();
    let Error::Transport(error) = client.campaign("slow").await.unwrap_err() else {
        panic!("expected transport error")
    };
    assert!(error.is_timeout());
}

#[test]
fn normalizes_hosted_and_self_hosted_urls_without_exposing_the_token() {
    for (input, expected) in [
        (
            "https://demo.mailcoach.app",
            "https://demo.mailcoach.app/api/",
        ),
        (
            "https://demo.mailcoach.app/api/",
            "https://demo.mailcoach.app/api/",
        ),
        (
            "https://example.com/mailcoach",
            "https://example.com/mailcoach/api/",
        ),
        (
            "https://example.com/mailcoach/api",
            "https://example.com/mailcoach/api/",
        ),
    ] {
        let client = Mailcoach::new("fixture-token", input).unwrap();
        assert_eq!(client.endpoint(), expected);
        assert!(!format!("{client:?}").contains("fixture-token"));
    }
    for input in [
        "not a URL",
        "ftp://example.com",
        "https://user:secret@example.com",
        "https://example.com?token=secret",
        "https://example.com/#fragment",
    ] {
        assert!(matches!(
            Mailcoach::new("fixture-token", input),
            Err(Error::Config(ConfigError::InvalidEndpoint))
        ));
    }
    for (token, expected) in [
        ("", ConfigError::MissingToken),
        ("  ", ConfigError::MissingToken),
        ("bad\r\ntoken", ConfigError::InvalidToken),
    ] {
        assert!(matches!(
            Mailcoach::new(token, "https://example.com"),
            Err(Error::Config(error)) if error == expected
        ));
    }
}

#[test]
fn rejects_a_zero_timeout_without_contacting_mailcoach() {
    assert!(matches!(
        Mailcoach::with_timeout("fixture-token", "http://127.0.0.1:9", Duration::ZERO),
        Err(Error::Config(ConfigError::InvalidTimeout))
    ));
}

#[tokio::test]
async fn encodes_identifiers_as_single_path_segments_and_rejects_dot_segments() {
    let server = MockServer::start().await;
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();
    Mock::given(path("/api/campaigns/id%2Fwith%3Fquery%23fragment"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"data":campaign("encoded", "Encoded")})),
        )
        .expect(1)
        .mount(&server)
        .await;
    assert_eq!(
        client
            .campaign("id/with?query#fragment")
            .await
            .unwrap()
            .uuid,
        "encoded"
    );
    for uuid in ["", " ", ".", ".."] {
        assert!(matches!(
            client.campaign(uuid).await,
            Err(Error::InvalidIdentifier)
        ));
    }
}

#[test]
fn subscription_status_requires_confirmation_without_unsubscription() {
    for (confirmed, unsubscribed, expected) in [
        (false, false, false),
        (true, false, true),
        (true, true, false),
        (false, true, false),
    ] {
        let mut data = subscriber();
        data["subscribed_at"] = if confirmed {
            json!("2026-11-01T00:00:00Z")
        } else {
            Value::Null
        };
        data["unsubscribed_at"] = if unsubscribed {
            json!("2026-11-02T00:00:00Z")
        } else {
            Value::Null
        };
        let subscriber: spatie_mailcoach_sdk::Subscriber = serde_json::from_value(data).unwrap();
        assert_eq!(subscriber.is_subscribed(), expected);
    }
}
