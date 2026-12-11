use dioxus::prelude::*;
use shadcn_dioxus::{
    Accordion, AccordionContent, AccordionItem, AccordionMode, AccordionTrigger,
};

const ITEMS: &[(&str, &str, &str)] = &[
    (
        "notifications",
        "Notification Settings",
        "Manage how you receive notifications. You can enable email alerts for updates or push notifications for mobile devices.",
    ),
    (
        "privacy",
        "Privacy & Security",
        "Control your privacy settings and security preferences. Enable two-factor authentication, manage connected devices, review active sessions, and configure data sharing preferences. You can also download your data or delete your account.",
    ),
    (
        "billing",
        "Billing & Subscription",
        "View your current plan, payment history, and upcoming invoices. Update your payment method, change your subscription tier, or cancel your subscription.",
    ),
];

#[component]
pub fn AccordionMultiple() -> Element {
    rsx! {
        Accordion {
            mode: AccordionMode::Multiple,
            default_values: Some(vec!["notifications".to_string()]),
            class: "max-w-lg",
            for (value, trigger, content) in ITEMS {
                AccordionItem { key: "{value}", value: *value,
                    AccordionTrigger { "{trigger}" }
                    AccordionContent { "{content}" }
                }
            }
        }
    }
}
