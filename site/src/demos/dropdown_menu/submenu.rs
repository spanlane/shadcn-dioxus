use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuPortal, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub,
    DropdownMenuSubContent, DropdownMenuSubTrigger, DropdownMenuTrigger,
};

#[component]
pub fn DropdownMenuSubmenu() -> Element {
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
                    DropdownMenuItem { "Team" }
                    DropdownMenuSub {
                        DropdownMenuSubTrigger { "Invite users" }
                        DropdownMenuPortal {
                            DropdownMenuSubContent {
                                DropdownMenuItem { "Email" }
                                DropdownMenuItem { "Message" }
                                DropdownMenuSub {
                                    DropdownMenuSubTrigger { "More options" }
                                    DropdownMenuPortal {
                                        DropdownMenuSubContent {
                                            DropdownMenuItem { "Calendly" }
                                            DropdownMenuItem { "Slack" }
                                            DropdownMenuSeparator {}
                                            DropdownMenuItem { "Webhook" }
                                        }
                                    }
                                }
                                DropdownMenuSeparator {}
                                DropdownMenuItem { "Advanced..." }
                            }
                        }
                    }
                    DropdownMenuItem {
                        "New Team"
                        DropdownMenuShortcut { "⌘+T" }
                    }
                }
            }
        }
    }
}
