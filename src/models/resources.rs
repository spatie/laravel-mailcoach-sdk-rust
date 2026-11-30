use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

macro_rules! resource {
    ($(#[$meta:meta])* $name:ident { $($field:ident: $kind:ty),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Deserialize, Serialize)]
        pub struct $name {
            $(#[doc = concat!("Server `", stringify!($field), "` attribute, when supplied.")]
            pub $field: $kind,)*
            /// Additional server attributes, preserved on serialization.
            #[serde(flatten)]
            pub extra: BTreeMap<String, Value>,
        }
    };
}

resource! {
    /// Audience list settings and statistics.
    EmailList {
        uuid: String, name: String,
        active_subscribers_count: Option<u64>, campaigns_feed_enabled: Option<bool>,
        default_from_email: Option<String>, default_from_name: Option<String>,
        default_reply_to_mail: Option<String>, allow_form_subscriptions: Option<bool>,
        honeypot_field: Option<String>, redirect_after_subscribed: Option<String>,
        redirect_after_already_subscribed: Option<String>, redirect_after_subscription_pending: Option<String>,
        redirect_after_unsubscribed: Option<String>, requires_confirmation: Option<bool>,
        confirmation_mail_subject: Option<String>, confirmation_mail_content: Option<String>,
        confirmation_mailable_class: Option<String>, campaign_mailer: Option<String>,
        automation_mailer: Option<String>, transactional_mailer: Option<String>, report_recipients: Option<String>,
        report_campaign_sent: Option<bool>, report_campaign_summary: Option<bool>, report_email_list_summary: Option<bool>,
        email_list_summary_sent_at: Option<String>, created_at: Option<String>, updated_at: Option<String>,
    }
}

resource! {
    /// A tag belonging to an audience list.
    Tag {
        uuid: String, name: String, email_list_uuid: Option<String>,
        created_at: Option<String>, updated_at: Option<String>,
    }
}

resource! {
    /// Reusable campaign template.
    Template {
        uuid: String, name: String, html: Option<String>, structured_html: Option<String>,
        created_at: Option<String>, updated_at: Option<String>,
    }
}

resource! {
    /// Automation mail content and delivery statistics.
    AutomationMail {
        uuid: String, name: Option<String>, template_uuid: Option<String>, from_email: Option<String>,
        subject: Option<String>, html: Option<String>, structured_html: Option<String>,
        email_html: Option<String>, webview_html: Option<String>, fields: Option<Value>,
        mailable_class: Option<String>, utm_tags: Option<bool>, add_subscriber_tags: Option<bool>,
        add_subscriber_link_tags: Option<bool>, sent_to_number_of_subscribers: Option<u64>,
        open_count: Option<u64>, unique_open_count: Option<u64>, open_rate: Option<f64>,
        click_count: Option<u64>, unique_click_count: Option<u64>, click_rate: Option<f64>,
        created_at: Option<String>, updated_at: Option<String>,
    }
}

resource! {
    /// A recorded transactional mail. Recipient values may be strings or arrays.
    TransactionalMail {
        uuid: String, subject: Option<String>, from: Option<String>, to: Option<Value>,
        cc: Option<Value>, bcc: Option<Value>, body: Option<String>, html: Option<String>, created_at: Option<String>,
    }
}

resource! {
    /// A named transactional template. Recipient values may be strings or arrays.
    TransactionalMailTemplate {
        uuid: String, name: String, to: Option<Value>, cc: Option<Value>, bcc: Option<Value>,
        subject: Option<String>, html: Option<String>, store_mail: Option<bool>, created_at: Option<String>,
    }
}

resource! {
    /// Subscriber open statistics for a campaign.
    CampaignOpen {
        uuid: Option<String>, subscriber_email_list_uuid: String, subscriber_uuid: String,
        subscriber_email: String, open_count: u64, first_opened_at: String,
    }
}

resource! {
    /// Link click statistics for a campaign.
    CampaignClick { uuid: String, url: String, unique_click_count: u64, click_count: u64 }
}

resource! {
    /// A campaign bounce, which has no resource UUID in the API.
    CampaignBounce {
        subscriber_uuid: String, subscriber_email_list_uuid: String, subscriber_email: String,
        bounce_count: u64, r#type: String, created_at: String,
    }
}

resource! {
    /// A campaign unsubscribe, identified by campaign and subscriber.
    CampaignUnsubscribe { campaign_uuid: String, subscriber_uuid: String, subscriber_email: String }
}
