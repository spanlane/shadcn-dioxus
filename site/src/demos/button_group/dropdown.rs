use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Check, ChevronDown, Copy, Share, Trash, TriangleAlert, UserRoundX, VolumeOff,
};
use shadcn_dioxus::{
    Button, ButtonGroup, ButtonVariant, DropdownMenu, DropdownMenuAlign, DropdownMenuContent,
    DropdownMenuGroup, DropdownMenuItem, DropdownMenuItemVariant, DropdownMenuSeparator,
    DropdownMenuTrigger,
};

#[component]
pub fn ButtonGroupDropdown() -> Element {
    rsx! {
        ButtonGroup {
            Button { variant: ButtonVariant::Outline, "Follow" }
            DropdownMenu {
                DropdownMenuTrigger {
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
                DropdownMenuContent { align: DropdownMenuAlign::End, class: "w-48",
                    DropdownMenuGroup {
                        DropdownMenuItem {
                            VolumeOff { "aria-hidden": "true" }
                            "Mute Conversation"
                        }
                        DropdownMenuItem {
                            Check { "aria-hidden": "true" }
                            "Mark as Read"
                        }
                        DropdownMenuItem {
                            TriangleAlert { "aria-hidden": "true" }
                            "Report Conversation"
                        }
                        DropdownMenuItem {
                            UserRoundX { "aria-hidden": "true" }
                            "Block User"
                        }
                        DropdownMenuItem {
                            Share { "aria-hidden": "true" }
                            "Share Conversation"
                        }
                        DropdownMenuItem {
                            Copy { "aria-hidden": "true" }
                            "Copy Conversation"
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuGroup {
                        DropdownMenuItem { variant: DropdownMenuItemVariant::Destructive,
                            Trash { "aria-hidden": "true" }
                            "Delete Conversation"
                        }
                    }
                }
            }
        }
    }
}
