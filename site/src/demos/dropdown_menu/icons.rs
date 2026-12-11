use dioxus::prelude::*;
use dioxus_icons::lucide::{CreditCard, LogOut, Settings, User};
use shadcn_dioxus::{
    Button, ButtonVariant, DropdownMenu, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuSeparator, DropdownMenuTrigger,
};

#[component]
pub fn DropdownMenuIcons() -> Element {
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
                DropdownMenuItem {
                    User { class: "size-4", "aria-hidden": "true" }
                    "Profile"
                }
                DropdownMenuItem {
                    CreditCard { class: "size-4", "aria-hidden": "true" }
                    "Billing"
                }
                DropdownMenuItem {
                    Settings { class: "size-4", "aria-hidden": "true" }
                    "Settings"
                }
                DropdownMenuSeparator {}
                DropdownMenuItem {
                    variant: DropdownMenuItemVariant::Destructive,
                    LogOut { class: "size-4", "aria-hidden": "true" }
                    "Log out"
                }
            }
        }
    }
}
