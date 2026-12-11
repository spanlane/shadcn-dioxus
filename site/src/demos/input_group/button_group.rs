use dioxus::prelude::*;
use dioxus_icons::lucide::Link2;
use shadcn_dioxus::{
    ButtonGroup, ButtonGroupText, InputGroup, InputGroupAddon, InputGroupAddonAlign,
    InputGroupInput, Label,
};

#[component]
pub fn InputGroupButtonGroup() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-sm gap-6",
            ButtonGroup {
                class: "w-full",
                ButtonGroupText {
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
                InputGroup {
                    InputGroupInput { id: "input-group-url-slug" }
                    InputGroupAddon {
                        align: InputGroupAddonAlign::InlineEnd,
                        Link2 { class: "size-4", "aria-hidden": "true" }
                    }
                }
                ButtonGroupText { outlined: true, ".com" }
            }
        }
    }
}
