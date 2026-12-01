use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, CheckedState, DropdownMenu, DropdownMenuAlign,
    DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub, DropdownMenuSubContent,
    DropdownMenuSubTrigger, DropdownMenuTrigger,
};

#[component]
pub fn DropdownMenuDemo() -> Element {
    let mut show_status_bar = use_signal(|| CheckedState::Checked);
    let mut panel_position = use_signal(|| "bottom".to_string());

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            DropdownMenu {
                DropdownMenuTrigger {
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Outline,
                                attributes: attrs,
                                "Open Menu"
                            }
                        }
                    }),
                }
                DropdownMenuContent {
                    class: "w-56",
                    align: DropdownMenuAlign::Start,
                    DropdownMenuLabel { "My Account" }
                    DropdownMenuGroup {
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
                        DropdownMenuSub {
                            DropdownMenuSubTrigger { "Invite users" }
                            DropdownMenuSubContent {
                                DropdownMenuItem { "Email" }
                                DropdownMenuItem { "Message" }
                                DropdownMenuSeparator {}
                                DropdownMenuItem { "More..." }
                            }
                        }
                        DropdownMenuCheckboxItem {
                            checked: Some(show_status_bar()),
                            on_checked_change: move |next: CheckedState| show_status_bar.set(next),
                            "Status Bar"
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuLabel { "Panel Position" }
                    DropdownMenuRadioGroup {
                        value: panel_position(),
                        on_value_change: move |val: String| panel_position.set(val),
                        DropdownMenuRadioItem { value: "top", "Top" }
                        DropdownMenuRadioItem { value: "bottom", "Bottom" }
                        DropdownMenuRadioItem { value: "right", "Right" }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem {
                        variant: DropdownMenuItemVariant::Destructive,
                        "Log out"
                        DropdownMenuShortcut { "⇧⌘Q" }
                    }
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                "Panel position: {panel_position}"
            }
        }
    }
}
