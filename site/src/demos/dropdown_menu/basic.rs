use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, DropdownMenu};

#[component]
pub fn DropdownMenuBasic() -> Element {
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
                DropdownMenu::Group {
                    DropdownMenu::Label { "My Account" }
                    DropdownMenu::Item { "Profile" }
                    DropdownMenu::Item { "Billing" }
                    DropdownMenu::Item { "Settings" }
                }
                DropdownMenu::Separator {}
                DropdownMenu::Item { "GitHub" }
                DropdownMenu::Item { "Support" }
                DropdownMenu::Item { disabled: true, "API" }
            }
        }
    }
}
