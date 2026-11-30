//! Framework integration uses the real pinned framework and a local HTTP fixture.
#![cfg(feature = "laravel")]

use std::sync::Arc;

use serde_json::json;
use spatie_mailcoach_sdk::{Mailcoach, MailcoachConfig, MailcoachServiceProvider};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{header, path},
};

#[tokio::test]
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
            providers.add(MailcoachServiceProvider);
        })
        .with_config(move |config, _| {
            config.set(MailcoachConfig {
                api_token: "framework-fixture-token".into(),
                endpoint,
            });
        })
        .create();

    let client: Arc<Mailcoach> = app.resolve::<Mailcoach>().await.into();
    let same: Arc<Mailcoach> = app.resolve::<Mailcoach>().await.into();

    assert!(Arc::ptr_eq(&client, &same));
    assert_eq!(client.campaign("fixture").await.unwrap().uuid, "fixture");
    assert!(
        !format!("{:?}", app.config().section::<MailcoachConfig>())
            .contains("framework-fixture-token")
    );
}

#[tokio::test]
async fn invalid_configuration_fails_resolution_instead_of_registering_a_dummy_client() {
    let app = laravel::Application::configure()
        .with_providers(|providers| {
            providers.add(MailcoachServiceProvider);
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
