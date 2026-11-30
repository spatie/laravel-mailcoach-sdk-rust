//! Framework integration uses the real pinned framework and a local HTTP fixture.
#![cfg(feature = "laravel")]

use std::sync::Arc;

use serde_json::json;
use spatie_mailcoach_sdk::{Mailcoach, MailcoachConfig, service_provider};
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

    let client: Arc<Mailcoach> = app.resolve::<Mailcoach>().await.into();
    let same: Arc<Mailcoach> = app.resolve::<Mailcoach>().await.into();

    assert!(Arc::ptr_eq(&client, &same));
    assert_eq!(client.campaign("fixture").await.unwrap().uuid, "fixture");
    assert!(
        !format!("{:?}", app.config().section::<MailcoachConfig>())
            .contains("framework-fixture-token")
    );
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
        .with_env("MAILCOACH_ENDPOINT", &endpoint)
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
    let client: Arc<Mailcoach> = app.resolve::<Mailcoach>().await.into();
    assert_eq!(client.endpoint(), format!("{}/custom/api/", server.uri()));
    assert!(server.received_requests().await.unwrap().is_empty());
}
