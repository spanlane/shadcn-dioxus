use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuTrigger,
};

#[component]
pub fn DropdownMenuShortcuts() -> Element {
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
                DropdownMenuGroup {
                    DropdownMenuLabel { "My Account" }
                    DropdownMenuItem {
                        "Profile"
                        DropdownMenuShortcut { "⇧⌘P" }
                    }
                    DropdownMenuItem {
                        "Billing"
                        DropdownMenuShortcut { "⌘B" }
                    }
                    DropdownMenuItem {
                        "Settings"
                        DropdownMenuShortcut { "⌘S" }
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuItem {
                    "Log out"
                    DropdownMenuShortcut { "⇧⌘Q" }
                }
            }
        }
    }
}
