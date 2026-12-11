use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Popover, PopoverAlign, PopoverContent, PopoverDescription,
    PopoverHeader, PopoverTitle, PopoverTrigger,
};

#[component]
pub fn PopoverBasic() -> Element {
    rsx! {
        Popover {
            PopoverTrigger {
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
            PopoverContent { align: PopoverAlign::Start,
                PopoverHeader {
                    PopoverTitle { "Dimensions" }
                    PopoverDescription { "Set the dimensions for the layer." }
                }
            }
        }
    }
}
