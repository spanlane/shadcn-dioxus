use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, DropdownMenu, DropdownMenuAlign, DropdownMenuContent,
    DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel, DropdownMenuPortal,
    DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub, DropdownMenuSubContent,
    DropdownMenuSubTrigger, DropdownMenuTrigger,
};

#[component]
pub fn DropdownMenuDemo() -> Element {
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
                class: "w-40",
                align: DropdownMenuAlign::Start,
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
                DropdownMenuGroup {
                    DropdownMenuItem { "Team" }
                    DropdownMenuSub {
                        DropdownMenuSubTrigger { "Invite users" }
                        DropdownMenuPortal {
                            DropdownMenuSubContent {
                                DropdownMenuItem { "Email" }
                                DropdownMenuItem { "Message" }
                                DropdownMenuSeparator {}
                                DropdownMenuItem { "More..." }
                            }
                        }
                    }
                    DropdownMenuItem {
                        "New Team"
                        DropdownMenuShortcut { "⌘+T" }
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuGroup {
                    DropdownMenuItem { "GitHub" }
                    DropdownMenuItem { "Support" }
                    DropdownMenuItem { disabled: true, "API" }
                }
                DropdownMenuSeparator {}
                DropdownMenuGroup {
                    DropdownMenuItem {
                        "Log out"
                        DropdownMenuShortcut { "⇧⌘Q" }
                    }
                }
            }
        }
    }
}
