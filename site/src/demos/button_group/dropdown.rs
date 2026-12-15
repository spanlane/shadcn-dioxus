use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Check, ChevronDown, Copy, Share, Trash, TriangleAlert, UserRoundX, VolumeOff,
};
use shadcn_dioxus::{
    Button, ButtonGroup, ButtonVariant, DropdownMenu, DropdownMenuAlign, DropdownMenuItemVariant,
};

#[component]
pub fn ButtonGroupDropdown() -> Element {
    rsx! {
        ButtonGroup::Root {
            Button { variant: ButtonVariant::Outline, "Follow" }
            DropdownMenu::Root {
                DropdownMenu::Trigger {
                    child: Callback::new(|attrs: Vec<Attribute>| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Outline,
                                class: "ps-2!",
                                "aria-label": "More follow options",
                                attributes: attrs,
                                ChevronDown { "aria-hidden": "true" }
                            }
                        }
                    }),
                }
                DropdownMenu::Content { align: DropdownMenuAlign::End, class: "w-44",
                    DropdownMenu::Group {
                        DropdownMenu::Item {
                            VolumeOff { "aria-hidden": "true" }
                            "Mute Conversation"
                        }
                        DropdownMenu::Item {
                            Check { "aria-hidden": "true" }
                            "Mark as Read"
                        }
                        DropdownMenu::Item {
                            TriangleAlert { "aria-hidden": "true" }
                            "Report Conversation"
                        }
                        DropdownMenu::Item {
                            UserRoundX { "aria-hidden": "true" }
                            "Block User"
                        }
                        DropdownMenu::Item {
                            Share { "aria-hidden": "true" }
                            "Share Conversation"
                        }
                        DropdownMenu::Item {
                            Copy { "aria-hidden": "true" }
                            "Copy Conversation"
                        }
                    }
                    DropdownMenu::Separator {}
                    DropdownMenu::Group {
                        DropdownMenu::Item { variant: DropdownMenuItemVariant::Destructive,
                            Trash { "aria-hidden": "true" }
                            "Delete Conversation"
                        }
                    }
                }
            }
        }
    }
}
