use dioxus::prelude::*;
use shadcn_dioxus::{Accordion, AccordionMode};

#[component]
pub fn AccordionDisabled() -> Element {
    rsx! {
        Accordion::Root {
            mode: AccordionMode::Single { collapsible: true },
            class: "w-full",
            Accordion::Item { value: "item-1",
                Accordion::Trigger { "Can I access my account history?" }
                Accordion::Content {
                    "Yes, you can view your complete account history including all transactions, plan changes, and support tickets in the Account History section of your dashboard."
                }
            }
            Accordion::Item { value: "item-2", disabled: true,
                Accordion::Trigger { "Premium feature information" }
                Accordion::Content {
                    "This section contains information about premium features. Upgrade your plan to access this content."
                }
            }
            Accordion::Item { value: "item-3",
                Accordion::Trigger { "How do I update my email address?" }
                Accordion::Content {
                    "You can update your email address in your account settings. You'll receive a verification email at your new address to confirm the change."
                }
            }
        }
    }
}
