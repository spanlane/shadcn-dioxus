use dioxus::prelude::*;
use shadcn_dioxus::icons::{Check, Search};
use shadcn_dioxus::{
    InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupButton, InputGroupButtonSize,
    InputGroupInput, InputGroupText,
};

#[component]
pub fn InputGroupDemo() -> Element {
    let mut query = use_signal(String::new);
    let mut confirmed = use_signal(|| false);

    rsx! {
        div {
            class: "flex w-full max-w-sm flex-col gap-4",
            InputGroup {
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineStart,
                    InputGroupText { Search {} }
                }
                InputGroupInput {
                    placeholder: "Search components...",
                    value: "{query}",
                    oninput: move |evt: FormEvent| query.set(evt.value()),
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    has_button: true,
                    InputGroupButton {
                        size: InputGroupButtonSize::Xs,
                        on_press: move |_| query.set(String::new()),
                        "Clear"
                    }
                }
            }
            InputGroup {
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineStart,
                    InputGroupText { "https://" }
                }
                InputGroupInput {
                    placeholder: "example.com",
                }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    has_button: true,
                    InputGroupButton {
                        size: InputGroupButtonSize::IconXs,
                        "aria-label": "Confirm domain",
                        on_press: move |_| confirmed.set(!confirmed()),
                        Check {}
                    }
                }
            }
            if confirmed() {
                p {
                    class: "text-xs text-muted-foreground",
                    "Domain saved."
                }
            }
        }
    }
}
