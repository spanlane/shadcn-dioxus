use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, DropdownMenu};

#[component]
pub fn DropdownMenuSubmenu() -> Element {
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
                    DropdownMenu::Item { "Team" }
                    DropdownMenu::Sub {
                        DropdownMenu::SubTrigger { "Invite users" }
                        DropdownMenu::Portal {
                            DropdownMenu::SubContent {
                                DropdownMenu::Item { "Email" }
                                DropdownMenu::Item { "Message" }
                                DropdownMenu::Sub {
                                    DropdownMenu::SubTrigger { "More options" }
                                    DropdownMenu::Portal {
                                        DropdownMenu::SubContent {
                                            DropdownMenu::Item { "Calendly" }
                                            DropdownMenu::Item { "Slack" }
                                            DropdownMenu::Separator {}
                                            DropdownMenu::Item { "Webhook" }
                                        }
                                    }
                                }
                                DropdownMenu::Separator {}
                                DropdownMenu::Item { "Advanced..." }
                            }
                        }
                    }
                    DropdownMenu::Item {
                        "New Team"
                        DropdownMenu::Shortcut { "⌘+T" }
                    }
                }
            }
        }
    }
}
