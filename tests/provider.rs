//! Framework integration uses the real pinned framework and a local HTTP fixture.
#![cfg(feature = "laravel")]

use std::sync::Arc;

use laravel::http::client;
use serde_json::json;
use spatie_mailcoach_sdk::{ApiErrorKind, Error, Mailcoach, MailcoachConfig, service_provider};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{header, path},
};

#[laravel::test]
async fn resolves_singleton_with_application_configuration_and_makes_authenticated_request() {
    let server = MockServer::start().await;
    Mock::given(path("/api/campaigns/fixture"))
        .and(header("authorization", "Bearer framework-fixture-token"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(
                json!({"data":{"uuid":"fixture","name":"Fixture","status":"draft"}}),
            ),
        )
        .expect(1)
        .mount(&server)
        .await;
    let endpoint = server.uri();
    let app = laravel::Application::configure()
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(move |config, _| {
            config.set(MailcoachConfig {
                api_token: "framework-fixture-token".into(),
                endpoint,
            });
        })
        .create();

    app.scope(async || {
        let client: Arc<Mailcoach> = app.resolve::<Mailcoach>().await.into();
        let same: Arc<Mailcoach> = app.resolve::<Mailcoach>().await.into();

        assert!(Arc::ptr_eq(&client, &same));
        assert_eq!(client.campaign("fixture").await.unwrap().uuid, "fixture");
        assert!(
            !format!("{:?}", app.config().section::<MailcoachConfig>())
                .contains("framework-fixture-token")
        );
    })
    .await;
}

#[laravel::test]
async fn invalid_configuration_fails_resolution_instead_of_registering_a_dummy_client() {
    let app = laravel::Application::configure()
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.set(MailcoachConfig {
                api_token: String::new(),
                endpoint: "https://example.com".into(),
            });
        })
        .create();

    let result = app
        .scope(async || laravel::resolve::<Mailcoach>().await)
        .await;
    assert!(result.is_err());
}

#[laravel::test]
async fn environment_defaults_are_loaded_and_application_binding_can_override_the_client() {
    let server = MockServer::start().await;
    let endpoint = server.uri();
    let app = laravel::Application::configure()
        .with_env("MAILCOACH_API_TOKEN", "env-token")
        .with_env("MAILCOACH_API_ENDPOINT", &endpoint)
        .with_env("MAILCOACH_TOKEN", "mailer-only-token")
        .with_env("MAILCOACH_DOMAIN", "mailer.example.test")
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_services(move |bindings| {
            bindings
                .instance(Mailcoach::new("custom-token", &format!("{endpoint}/custom")).unwrap());
        })
        .create();

    assert_eq!(
        app.config().section::<MailcoachConfig>().api_token,
        "env-token"
    );
    assert_eq!(
        app.config().section::<MailcoachConfig>().endpoint,
        server.uri()
    );
    let client: Arc<Mailcoach> = app.resolve::<Mailcoach>().await.into();
    assert_eq!(client.endpoint(), format!("{}/custom/api/", server.uri()));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[laravel::test]
async fn provider_uses_sdk_credentials_and_endpoint_for_requests() {
    let server = MockServer::start().await;
    Mock::given(path("/api/campaigns/environment"))
        .and(header("authorization", "Bearer sdk-env-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"uuid": "environment", "name": "From environment", "status": "draft"}
        })))
        .expect(1)
        .mount(&server)
        .await;
    let app = laravel::Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .replace_env(laravel::config::Env::from_iter([
            ("MAILCOACH_API_TOKEN", "sdk-env-token"),
            ("MAILCOACH_API_ENDPOINT", server.uri().as_str()),
            ("MAILCOACH_TOKEN", "mailer-only-token"),
            ("MAILCOACH_DOMAIN", "mailer.example.test"),
            ("MAILCOACH_ENDPOINT", "http://127.0.0.1:9/obsolete"),
        ]))
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .create();

    app.scope(async || {
        let client = app.resolve::<Mailcoach>().await;
        assert_eq!(
            client.campaign("environment").await.unwrap().uuid,
            "environment"
        );
    })
    .await;
}

fn application() -> laravel::Application {
    laravel::Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.set(MailcoachConfig {
                api_token: "native-test-token".into(),
                endpoint: "https://mailcoach.spatie.be/newsletters".into(),
            });
        })
        .create()
}

#[laravel::test(app = application)]
async fn provider_uses_native_fakes_for_reads_and_writes(app: laravel::Application) {
    let http = client::fake()
        .with(
            "*/campaigns/newsletter",
            json!({"data":{"uuid":"newsletter","name":"Spatie news","status":"draft"}}),
        )
        .with("*/campaigns/newsletter/send", 204)
        .with(
            "*/email-lists/readers/subscribers",
            json!({"data":{"uuid":"subscriber","email_list_uuid":"readers","email":"hello@spatie.be"}}),
        )
        .prevent_stray_requests();
    let sdk = app.resolve::<Mailcoach>().await;
    assert_eq!(
        sdk.campaign("newsletter").await.unwrap().name,
        "Spatie news"
    );
    sdk.send("newsletter").await.unwrap();
    let attributes = json!({"email":"hello@spatie.be","extra_attributes":{"locale":"nl"}});
    assert_eq!(
        sdk.create_subscriber("readers", &attributes)
            .await
            .unwrap()
            .uuid,
        "subscriber"
    );
    http.assert_sent_count(3);
    http.assert_sent(|request| {
        request.url() == "https://mailcoach.spatie.be/newsletters/api/campaigns/newsletter/send"
            && request.method() == laravel::http::Method::POST
            && request.has_header("authorization", "Bearer native-test-token")
            && request.has_header("accept", "application/json")
    });
    http.assert_sent(|request| {
        request.url()
            == "https://mailcoach.spatie.be/newsletters/api/email-lists/readers/subscribers"
            && request.method() == laravel::http::Method::POST
            && request.data() == attributes
    });
    assert!(!format!("{sdk:?}").contains("native-test-token"));
}

#[laravel::test(app = application)]
async fn native_writes_preserve_failures_without_retries(app: laravel::Application) {
    let sdk = app.resolve::<Mailcoach>().await;
    for (status, kind) in [
        (307, ApiErrorKind::UnexpectedStatus),
        (422, ApiErrorKind::Validation),
        (429, ApiErrorKind::RateLimited),
        (503, ApiErrorKind::Server),
    ] {
        let http = client::fake()
            .with(
                "*/campaigns/newsletter/send",
                client::response()
                    .status(status)
                    .header("retry-after", "Wed, 02 Dec 2026 12:00:00 GMT")
                    .json(json!({"message":"not sent","errors":{"email":["invalid"]}})),
            )
            .prevent_stray_requests();
        let Error::Api(error) = sdk.send("newsletter").await.unwrap_err() else {
            panic!("expected API error")
        };
        assert_eq!((error.status, error.kind), (status, kind));
        assert_eq!(error.message.as_deref(), Some("not sent"));
        assert_eq!(error.errors["email"], ["invalid"]);
        assert_eq!(
            error.retry_after.as_deref(),
            Some("Wed, 02 Dec 2026 12:00:00 GMT")
        );
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&error.body).unwrap()["message"],
            "not sent"
        );
        http.assert_sent_count(1);
    }
    let http = client::fake().with("*", client::failed_connection());
    assert!(matches!(
        sdk.send("newsletter").await,
        Err(Error::LaravelTransport(_))
    ));
    http.assert_sent_count(1);
}

#[laravel::test(app = application)]
async fn native_transport_refuses_live_redirects_and_enforces_timeout() {
    let server = MockServer::start().await;
    let target = MockServer::start().await;
    Mock::given(path("/api/campaigns/newsletter/send"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", target.uri()))
        .expect(1)
        .mount(&server)
        .await;
    let sdk = Mailcoach::with_laravel(
        "native-token",
        &server.uri(),
        std::time::Duration::from_millis(100),
    )
    .unwrap();
    let Error::Api(error) = sdk.send("newsletter").await.unwrap_err() else {
        panic!("expected redirect error")
    };
    assert_eq!(error.status, 307);
    assert!(target.received_requests().await.unwrap().is_empty());
    Mock::given(path("/api/campaigns/slow/send"))
        .respond_with(ResponseTemplate::new(200).set_delay(std::time::Duration::from_secs(1)))
        .expect(1)
        .mount(&server)
        .await;
    assert!(
        matches!(sdk.send("slow").await, Err(Error::LaravelTransport(error)) if error.is_timeout())
    );
}
