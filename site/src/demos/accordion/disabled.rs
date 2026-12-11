use dioxus::prelude::*;
use shadcn_dioxus::{
    Accordion, AccordionContent, AccordionItem, AccordionMode, AccordionTrigger,
};

#[component]
pub fn AccordionDisabled() -> Element {
    rsx! {
        Accordion {
            mode: AccordionMode::Single { collapsible: true },
            class: "w-full",
            AccordionItem { value: "item-1",
                AccordionTrigger { "Can I access my account history?" }
                AccordionContent {
                    "Yes, you can view your complete account history including all transactions, plan changes, and support tickets in the Account History section of your dashboard."
                }
            }
            AccordionItem { value: "item-2", disabled: true,
                AccordionTrigger { "Premium feature information" }
                AccordionContent {
                    "This section contains information about premium features. Upgrade your plan to access this content."
                }
            }
            AccordionItem { value: "item-3",
                AccordionTrigger { "How do I update my email address?" }
                AccordionContent {
                    "You can update your email address in your account settings. You'll receive a verification email at your new address to confirm the change."
                }
            }
        }
    }
}
