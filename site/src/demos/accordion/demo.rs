use dioxus::prelude::*;
use shadcn_dioxus::{Accordion, AccordionMode};

#[component]
pub fn AccordionDemo() -> Element {
    rsx! {
        Accordion::Root {
            mode: AccordionMode::Single { collapsible: true },
            default_value: "shipping",
            class: "max-w-lg",
            Accordion::Item { value: "shipping",
                Accordion::Trigger { "What are your shipping options?" }
                Accordion::Content {
                    "We offer standard (5-7 days), express (2-3 days), and overnight shipping. Free shipping on international orders."
                }
            }
            Accordion::Item { value: "returns",
                Accordion::Trigger { "What is your return policy?" }
                Accordion::Content {
                    "Returns accepted within 30 days. Items must be unused and in original packaging. Refunds processed within 5-7 business days."
                }
            }
            Accordion::Item { value: "support",
                Accordion::Trigger { "How can I contact customer support?" }
                Accordion::Content {
                    "Reach us via email, live chat, or phone. We respond within 24 hours during business days."
                }
            }
        }
    }
}
