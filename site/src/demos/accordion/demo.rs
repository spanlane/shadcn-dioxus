use dioxus::prelude::*;
use shadcn_dioxus::{
    Accordion, AccordionContent, AccordionItem, AccordionMode, AccordionTrigger,
};

#[component]
pub fn AccordionDemo() -> Element {
    rsx! {
        Accordion {
            mode: AccordionMode::Single { collapsible: true },
            default_value: "shipping",
            class: "max-w-lg",
            AccordionItem { value: "shipping",
                AccordionTrigger { "What are your shipping options?" }
                AccordionContent {
                    "We offer standard (5-7 days), express (2-3 days), and overnight shipping. Free shipping on international orders."
                }
            }
            AccordionItem { value: "returns",
                AccordionTrigger { "What is your return policy?" }
                AccordionContent {
                    "Returns accepted within 30 days. Items must be unused and in original packaging. Refunds processed within 5-7 business days."
                }
            }
            AccordionItem { value: "support",
                AccordionTrigger { "How can I contact customer support?" }
                AccordionContent {
                    "Reach us via email, live chat, or phone. We respond within 24 hours during business days."
                }
            }
        }
    }
}
