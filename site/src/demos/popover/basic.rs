use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Popover, PopoverAlign};

#[component]
pub fn PopoverBasic() -> Element {
    rsx! {
        Popover::Root {
            Popover::Trigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open Popover"
                        }
                    }
                }),
            }
            Popover::Content { align: PopoverAlign::Start,
                Popover::Header {
                    Popover::Title { "Dimensions" }
                    Popover::Description { "Set the dimensions for the layer." }
                }
            }
        }
    }
}
