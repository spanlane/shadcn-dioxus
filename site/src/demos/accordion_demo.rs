use dioxus::prelude::*;
use shadcn_dioxus::{
    Accordion, AccordionContent, AccordionItem, AccordionMode, AccordionTrigger,
};

#[component]
pub fn AccordionDemo() -> Element {
    rsx! {
        Accordion {
            mode: AccordionMode::Single { collapsible: true },
            default_value: "item-1",
            class: "w-full max-w-md",
            AccordionItem {
                value: "item-1",
                AccordionTrigger { "Product Information" }
                AccordionContent {
                    p {
                        "Our flagship design system combines headless WAI-ARIA primitives from monoxus with Tailwind v4 styling tokens."
                    }
                }
            }
            AccordionItem {
                value: "item-2",
                AccordionTrigger { "Shipping Details" }
                AccordionContent {
                    p {
                        "All components ship as copy-pasteable Rust source files with zero runtime JavaScript dependencies."
                    }
                }
            }
            AccordionItem {
                value: "item-3",
                AccordionTrigger { "Return Policy" }
                AccordionContent {
                    p {
                        "Every primitive is MIT-licensed and compiles cleanly across Web (WASM) and Blitz Native targets."
                    }
                }
            }
        }
    }
}
