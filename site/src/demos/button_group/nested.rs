use dioxus::prelude::*;
use dioxus_icons::lucide::{AudioLines, Plus};
use shadcn_dioxus::{
    Button, ButtonGroup, ButtonSize, ButtonVariant, InputGroup, InputGroupAddon,
    InputGroupAddonAlign, InputGroupInput, Tooltip, TooltipContent, TooltipTrigger,
};

#[component]
pub fn ButtonGroupNested() -> Element {
    rsx! {
        ButtonGroup { nested: true,
            ButtonGroup {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    "aria-label": "Add attachment",
                    Plus { "aria-hidden": "true" }
                }
            }
            ButtonGroup {
                InputGroup {
                    InputGroupInput { placeholder: "Send a message..." }
                    Tooltip {
                        TooltipTrigger {
                            child: Callback::new(|attrs: Vec<Attribute>| {
                                rsx! {
                                    InputGroupAddon {
                                        align: InputGroupAddonAlign::InlineEnd,
                                        attributes: attrs,
                                        AudioLines { class: "size-4", "aria-hidden": "true" }
                                    }
                                }
                            }),
                        }
                        TooltipContent { "Voice Mode" }
                    }
                }
            }
        }
    }
}
