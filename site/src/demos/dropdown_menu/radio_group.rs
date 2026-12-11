use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, DropdownMenu, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuTrigger,
};

#[component]
pub fn DropdownMenuRadioGroupDemo() -> Element {
    let mut position = use_signal(|| "bottom".to_string());

    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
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
            DropdownMenuContent {
                class: "w-32",
                DropdownMenuGroup {
                    DropdownMenuLabel { "Panel Position" }
                    DropdownMenuRadioGroup {
                        value: position(),
                        on_value_change: move |next: String| position.set(next),
                        DropdownMenuRadioItem { value: "top", "Top" }
                        DropdownMenuRadioItem { value: "bottom", "Bottom" }
                        DropdownMenuRadioItem { value: "right", "Right" }
                    }
                }
            }
        }
    }
}
