use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, DropdownMenu};

#[component]
pub fn DropdownMenuRadioGroupDemo() -> Element {
    let mut position = use_signal(|| "bottom".to_string());

    rsx! {
        DropdownMenu::Root {
            DropdownMenu::Trigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open"
                        }
                    }
                }),
            }
            DropdownMenu::Content {
                class: "w-32",
                DropdownMenu::Group {
                    DropdownMenu::Label { "Panel Position" }
                    DropdownMenu::RadioGroup {
                        value: position(),
                        on_value_change: move |next: String| position.set(next),
                        DropdownMenu::RadioItem { value: "top", "Top" }
                        DropdownMenu::RadioItem { value: "bottom", "Bottom" }
                        DropdownMenu::RadioItem { value: "right", "Right" }
                    }
                }
            }
        }
    }
}
