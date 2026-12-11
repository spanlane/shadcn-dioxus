use dioxus::prelude::*;
use shadcn_dioxus::{
    Accordion, AccordionContent, AccordionItem, AccordionMode, AccordionTrigger, Card, CardContent,
    CardDescription, CardHeader, CardTitle,
};

const ITEMS: &[(&str, &str, &str)] = &[
    (
        "plans",
        "What subscription plans do you offer?",
        "We offer three subscription tiers: Starter ($9/month), Professional ($29/month), and Enterprise ($99/month). Each plan includes increasing storage limits, API access, priority support, and team collaboration features.",
    ),
    (
        "billing",
        "How does billing work?",
        "Billing occurs automatically at the start of each billing cycle. We accept all major credit cards, PayPal, and ACH transfers for enterprise customers. You'll receive an invoice via email after each payment.",
    ),
    (
        "cancel",
        "How do I cancel my subscription?",
        "You can cancel your subscription anytime from your account settings. There are no cancellation fees or penalties. Your access will continue until the end of your current billing period.",
    ),
];

#[component]
pub fn AccordionCard() -> Element {
    rsx! {
        Card { class: "w-full max-w-sm",
            CardHeader { has_description: true,
                CardTitle { "Subscription & Billing" }
                CardDescription {
                    "Common questions about your account, plans, payments and cancellations."
                }
            }
            CardContent {
                Accordion {
                    mode: AccordionMode::Single { collapsible: true },
                    default_value: "plans",
                    for (value, trigger, content) in ITEMS {
                        AccordionItem { key: "{value}", value: *value,
                            AccordionTrigger { "{trigger}" }
                            AccordionContent { "{content}" }
                        }
                    }
                }
            }
        }
    }
}
