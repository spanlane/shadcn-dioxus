use dioxus::prelude::*;
use dioxus_icons::lucide::Link2;
use shadcn_dioxus::{ButtonGroup, InputGroup, InputGroupAddonAlign, Label};

#[component]
pub fn InputGroupButtonGroup() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-sm gap-6",
            ButtonGroup::Root {
                class: "w-full",
                ButtonGroup::Text {
                    outlined: true,
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        rsx! {
                            Label {
                                r#for: "input-group-url-slug",
                                attributes: attrs,
                                "https://"
                            }
                        }
                    }),
                }
                InputGroup::Root {
                    InputGroup::Input { id: "input-group-url-slug" }
                    InputGroup::Addon {
                        align: InputGroupAddonAlign::InlineEnd,
                        Link2 { class: "size-4", "aria-hidden": "true" }
                    }
                }
                ButtonGroup::Text { outlined: true, ".com" }
            }
        }
    }
}
