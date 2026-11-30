//! Endpoint contracts from the PHP SDK action tests, extended to all resource families.
use serde_json::{Value, json};
use spatie_mailcoach_sdk::{ListOptions, Mailcoach};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, method, path, query_param},
};

async fn fixture(server: &MockServer, verb: &str, uri: &str, body: Option<Value>, response: Value) {
    let mut mock = Mock::given(method(verb)).and(path(format!("/api/{uri}")));
    if let Some(body) = body {
        mock = mock.and(body_json(body));
    }
    mock.respond_with(ResponseTemplate::new(200).set_body_json(response))
        .expect(1)
        .mount(server)
        .await;
}

macro_rules! crud_contract {
    ($test:ident, $endpoint:literal, $list:ident, $get:ident, $create:ident, $update:ident, $delete:ident, $record:expr) => {
        #[tokio::test]
        async fn $test() {
            let server = MockServer::start().await;
            let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();
            let original = $record;
            let mut updated = original.clone();
            updated["name"] = json!("Updated name");
            fixture(&server, "GET", $endpoint, None, json!({"data":[original],"links":{},"meta":{"current_page":1,"total":1}})).await;
            fixture(&server, "GET", concat!($endpoint, "/123"), None, json!({"data":original})).await;
            fixture(&server, "POST", $endpoint, Some(json!({"name":"Welcome email","subject":"Welcome aboard"})), json!({"data":original})).await;
            fixture(&server, "PUT", concat!($endpoint, "/123"), Some(json!({"name":"Updated name"})), json!({"data":updated})).await;
            Mock::given(method("DELETE")).and(path(concat!("/api/", $endpoint, "/123")))
                .respond_with(ResponseTemplate::new(204)).expect(1).mount(&server).await;

            let page = client.$list(&ListOptions::default()).await.unwrap();
            assert_eq!(page.data[0].uuid, "123");
            assert_eq!(page.meta.total, 1);
            assert_eq!(client.$get("123").await.unwrap().uuid, "123");
            let created = client.$create(&json!({"name":"Welcome email","subject":"Welcome aboard"})).await.unwrap();
            assert_eq!(serde_json::to_value(created).unwrap()["subject"], "Welcome aboard");
            let updated = client.$update("123", &json!({"name":"Updated name"})).await.unwrap();
            assert_eq!(serde_json::to_value(updated).unwrap()["name"], "Updated name");
            client.$delete("123").await.unwrap();
            assert_eq!(server.received_requests().await.unwrap().len(), 5);
        }
    };
}

crud_contract!(
    automation_mail_crud,
    "automation-mails",
    automation_mails,
    automation_mail,
    create_automation_mail,
    update_automation_mail,
    delete_automation_mail,
    json!({"uuid":"123","name":"Welcome email","subject":"Welcome aboard"})
);
crud_contract!(
    email_list_crud,
    "email-lists",
    email_lists,
    email_list,
    create_email_list,
    update_email_list,
    delete_email_list,
    json!({"uuid":"123","name":"Welcome email","subject":"Welcome aboard"})
);
crud_contract!(
    template_crud,
    "templates",
    templates,
    template,
    create_template,
    update_template,
    delete_template,
    json!({"uuid":"123","name":"Welcome email","subject":"Welcome aboard"})
);
crud_contract!(
    campaign_crud,
    "campaigns",
    campaigns,
    campaign,
    create_campaign,
    update_campaign,
    delete_campaign,
    json!({"uuid":"123","name":"Welcome email","subject":"Welcome aboard","status":"draft"})
);

#[tokio::test]
async fn triggers_automation_for_multiple_subscribers_and_lists_filtered_mails() {
    let server = MockServer::start().await;
    fixture(
        &server,
        "POST",
        "automations/123/trigger",
        Some(json!({"subscribers":["abc","def"]})),
        json!({}),
    )
    .await;
    Mock::given(method("GET"))
        .and(path("/api/automation-mails"))
        .and(query_param("filter[name]", "Welcome + follow up"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data":[{"uuid":"abc","name":"Welcome email"},{"uuid":"def","name":"Follow up"}],
            "links":{},"meta":{"current_page":1,"total":2}
        })))
        .expect(1)
        .mount(&server)
        .await;
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();

    client
        .trigger_automation("123", &["abc", "def"])
        .await
        .unwrap();
    let page = client
        .automation_mails(&ListOptions::default().filter("name", "Welcome + follow up"))
        .await
        .unwrap();
    assert_eq!(
        page.data
            .iter()
            .map(|mail| mail.name.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["Welcome email", "Follow up"]
    );
}

#[tokio::test]
async fn sends_one_or_multiple_campaign_test_addresses_and_explicitly_sends_campaign() {
    let server = MockServer::start().await;
    fixture(
        &server,
        "POST",
        "campaigns/123/send-test",
        Some(json!({"email":"foo@bar.com,bar@foo.com"})),
        json!({}),
    )
    .await;
    fixture(
        &server,
        "POST",
        "campaigns/single/send-test",
        Some(json!({"email":"solo@example.com"})),
        json!({}),
    )
    .await;
    fixture(&server, "POST", "campaigns/123/send", None, json!({})).await;
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();
    client
        .send_test("123", &["foo@bar.com", "bar@foo.com"])
        .await
        .unwrap();
    client
        .send_test("single", &["solo@example.com"])
        .await
        .unwrap();
    client.send("123").await.unwrap();
}

#[tokio::test]
async fn updates_subscriber_with_patch_and_confirms_resends_and_deletes() {
    let server = MockServer::start().await;
    fixture(&server, "PATCH", "subscribers/reader", Some(json!({"first_name":"New","extra_attributes":{"connection":"custom"}})),
        json!({"data":{"uuid":"reader","email":"reader@example.com","email_list_uuid":"list","first_name":"New","extra_attributes":{"connection":"custom"}}})).await;
    for (verb, endpoint) in [
        ("POST", "subscribers/reader/confirm"),
        ("POST", "subscribers/reader/resend-confirmation"),
        ("DELETE", "subscribers/reader"),
    ] {
        Mock::given(method(verb))
            .and(path(format!("/api/{endpoint}")))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;
    }
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();
    let subscriber = client
        .update_subscriber(
            "reader",
            &json!({"first_name":"New","extra_attributes":{"connection":"custom"}}),
        )
        .await
        .unwrap();
    assert_eq!(subscriber.first_name.as_deref(), Some("New"));
    assert_eq!(subscriber.extra["extra_attributes"]["connection"], "custom");
    assert!(subscriber.is_unconfirmed());
    client.confirm_subscriber("reader").await.unwrap();
    client.resend_confirmation("reader").await.unwrap();
    client.delete_subscriber("reader").await.unwrap();
}

#[tokio::test]
async fn manages_list_tags_and_unsubscribes_email() {
    let server = MockServer::start().await;
    fixture(
        &server,
        "POST",
        "email-lists/list/tags",
        Some(json!({"name":"Rust"})),
        json!({"data":{"uuid":"tag","name":"Rust","email_list_uuid":"list"}}),
    )
    .await;
    fixture(
        &server,
        "PUT",
        "email-lists/list/tags/tag",
        Some(json!({"name":"Newsletter"})),
        json!({"data":{"uuid":"tag","name":"Newsletter"}}),
    )
    .await;
    fixture(
        &server,
        "DELETE",
        "email-lists/list/tags/tag",
        None,
        json!({}),
    )
    .await;
    fixture(
        &server,
        "POST",
        "email-lists/list/unsubscribe",
        Some(json!({"email":"reader+rust@example.com"})),
        json!({}),
    )
    .await;
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();
    assert_eq!(
        client
            .add_tag_to_email_list("list", &json!({"name":"Rust"}))
            .await
            .unwrap()
            .email_list_uuid
            .as_deref(),
        Some("list")
    );
    assert_eq!(
        client
            .update_tag_on_email_list("list", "tag", &json!({"name":"Newsletter"}))
            .await
            .unwrap()
            .name,
        "Newsletter"
    );
    client
        .delete_tag_from_email_list("list", "tag")
        .await
        .unwrap();
    client
        .unsubscribe_email("list", "reader+rust@example.com")
        .await
        .unwrap();
}

#[tokio::test]
async fn lists_all_campaign_statistics_with_their_distinct_response_shapes() {
    let server = MockServer::start().await;
    for (endpoint, record) in [
        (
            "opens",
            json!({"uuid":null,"subscriber_email_list_uuid":"list","subscriber_uuid":"reader","subscriber_email":"r@example.com","open_count":3,"first_opened_at":"2026-11-01"}),
        ),
        (
            "clicks",
            json!({"uuid":"click","url":"https://example.com","unique_click_count":2,"click_count":5}),
        ),
        (
            "bounces",
            json!({"subscriber_uuid":"reader","subscriber_email_list_uuid":"list","subscriber_email":"r@example.com","bounce_count":1,"type":"hard","created_at":"2026-11-01"}),
        ),
        (
            "unsubscribes",
            json!({"campaign_uuid":"123","subscriber_uuid":"reader","subscriber_email":"r@example.com"}),
        ),
    ] {
        fixture(
            &server,
            "GET",
            &format!("campaigns/123/{endpoint}"),
            None,
            json!({"data":[record],"links":{},"meta":{"current_page":1,"total":1}}),
        )
        .await;
    }
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();
    let options = ListOptions::default();
    assert_eq!(
        client.campaign_opens("123", &options).await.unwrap().data[0].open_count,
        3
    );
    assert_eq!(
        client.campaign_clicks("123", &options).await.unwrap().data[0].click_count,
        5
    );
    let bounce = client
        .campaign_bounces("123", &options)
        .await
        .unwrap()
        .data
        .remove(0);
    assert_eq!(bounce.r#type, "hard");
    assert_eq!(serde_json::to_value(bounce).unwrap()["type"], "hard");
    assert_eq!(
        client
            .campaign_unsubscribes("123", &options)
            .await
            .unwrap()
            .data[0]
            .subscriber_uuid,
        "reader"
    );
}

#[tokio::test]
async fn reads_transactional_mails_and_templates_and_sends_all_options() {
    let server = MockServer::start().await;
    let mail = json!({"uuid":"mail","subject":"Receipt","to":["a@example.com","b@example.com"],"cc":"c@example.com","html":"<h1>Receipt</h1>"});
    let template =
        json!({"uuid":"template","name":"receipt","to":"a@example.com","store_mail":false});
    for (endpoint, record) in [
        ("transactional-mails", &mail),
        ("transactional-mails/templates", &template),
    ] {
        Mock::given(method("GET"))
            .and(path(format!("/api/{endpoint}")))
            .and(query_param("filter[subject]", "Receipt + copy"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                json!({"data":[record],"links":{},"meta":{"current_page":1,"total":1}}),
            ))
            .expect(1)
            .mount(&server)
            .await;
        fixture(
            &server,
            "GET",
            &format!("{endpoint}/{}", record["uuid"].as_str().unwrap()),
            None,
            json!({"data":record}),
        )
        .await;
    }
    let payload = json!({"mail_name":"receipt","from":"sender@example.com","to":"a@example.com","cc":"c@example.com","bcc":"b@example.com","reply_to":"reply@example.com","subject":"Receipt","replacements":{"name":"Reader"},"attachments":[{"name":"receipt.txt","content":"aGVsbG8=","content_type":"text/plain","content_id":null}],"fake":true,"store":false});
    fixture(
        &server,
        "POST",
        "transactional-mails/send",
        Some(payload.clone()),
        json!({}),
    )
    .await;
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();
    let options = ListOptions::default().filter("subject", "Receipt + copy");
    assert_eq!(
        client.transactional_mails(&options).await.unwrap().data[0]
            .subject
            .as_deref(),
        Some("Receipt")
    );
    assert_eq!(
        client.transactional_mail("mail").await.unwrap().to.unwrap(),
        json!(["a@example.com", "b@example.com"])
    );
    assert_eq!(
        client
            .transactional_mail_templates(&options)
            .await
            .unwrap()
            .data[0]
            .name,
        "receipt"
    );
    assert_eq!(
        client
            .transactional_mail_template("template")
            .await
            .unwrap()
            .store_mail,
        Some(false)
    );
    client.send_transaction_mail(&payload).await.unwrap();
}

#[tokio::test]
async fn previous_page_preserves_query_and_rejects_foreign_links() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/api/templates"))
        .and(query_param("page", "1")).and(query_param("filter[name]", "A+B"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":[{"uuid":"first","name":"A+B"}],"links":{},"meta":{"current_page":1,"total":2}})))
        .expect(1).mount(&server).await;
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();
    let mut page: spatie_mailcoach_sdk::Page<spatie_mailcoach_sdk::Template> = serde_json::from_value(json!({"data":[],"links":{"prev":"templates?page=1&filter%5Bname%5D=A%2BB"},"meta":{"current_page":2,"total":2}})).unwrap();
    let first = client.previous_page(&page).await.unwrap().unwrap();
    assert_eq!(first.data[0].name, "A+B");
    assert!(client.previous_page(&first).await.unwrap().is_none());
    page.links.prev = Some("https://example.com/api/templates".into());
    assert!(matches!(
        client.previous_page(&page).await,
        Err(spatie_mailcoach_sdk::Error::InvalidInput(_))
    ));
}

#[tokio::test]
async fn custom_endpoints_cover_all_verbs_and_preserve_json_scalars_and_text() {
    let server = MockServer::start().await;
    let client = Mailcoach::new("fixture-token", &server.uri()).unwrap();
    for verb in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
        fixture(
            &server,
            verb,
            "custom",
            if verb == "GET" {
                None
            } else {
                Some(json!({"custom":false}))
            },
            json!(false),
        )
        .await;
    }
    Mock::given(path("/api/text"))
        .respond_with(ResponseTemplate::new(200).set_body_string("accepted"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path("/api/empty"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    assert_eq!(client.get("custom").await.unwrap(), false);
    assert_eq!(
        client
            .post("custom", &json!({"custom":false}))
            .await
            .unwrap(),
        false
    );
    assert_eq!(
        client
            .put("custom", &json!({"custom":false}))
            .await
            .unwrap(),
        false
    );
    assert_eq!(
        client
            .patch("custom", &json!({"custom":false}))
            .await
            .unwrap(),
        false
    );
    assert_eq!(
        client
            .delete("custom", Some(&json!({"custom":false})))
            .await
            .unwrap(),
        false
    );
    assert_eq!(client.get("text").await.unwrap(), "accepted");
    assert_eq!(client.get("empty").await.unwrap(), "");
    assert!(matches!(
        client
            .post("https://example.com/api/custom", &json!({}))
            .await,
        Err(spatie_mailcoach_sdk::Error::InvalidInput(_))
    ));
    assert!(matches!(
        client.get("../admin").await,
        Err(spatie_mailcoach_sdk::Error::InvalidInput(_))
    ));
    assert_eq!(server.received_requests().await.unwrap().len(), 7);
}
