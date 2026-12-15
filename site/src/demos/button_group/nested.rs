use dioxus::prelude::*;
use dioxus_icons::lucide::{AudioLines, Plus};
use shadcn_dioxus::{
    Button, ButtonGroup, ButtonSize, ButtonVariant, InputGroup, InputGroupAddonAlign, Tooltip,
};

#[component]
pub fn ButtonGroupNested() -> Element {
    rsx! {
        ButtonGroup::Root { nested: true,
            ButtonGroup::Root {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    "aria-label": "Add attachment",
                    Plus { "aria-hidden": "true" }
                }
            }
            ButtonGroup::Root {
                InputGroup::Root {
                    InputGroup::Input { placeholder: "Send a message..." }
                    Tooltip::Root {
                        Tooltip::Trigger {
                            child: Callback::new(|attrs: Vec<Attribute>| {
                                rsx! {
                                    InputGroup::Addon {
                                        align: InputGroupAddonAlign::InlineEnd,
                                        attributes: attrs,
                                        AudioLines { class: "size-4", "aria-hidden": "true" }
                                    }
                                }
                            }),
                        }
                        Tooltip::Content { "Voice Mode" }
                    }
                }
            }
        }
    }
}
