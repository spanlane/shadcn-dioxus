use dioxus::prelude::*;
use shadcn_dioxus::{
    CheckedState, ContextMenu, ContextMenuCheckboxItem, ContextMenuContent, ContextMenuGroup,
    ContextMenuItem, ContextMenuItemVariant, ContextMenuLabel, ContextMenuRadioGroup,
    ContextMenuRadioItem, ContextMenuSeparator, ContextMenuShortcut, ContextMenuSub,
    ContextMenuSubContent, ContextMenuSubTrigger, ContextMenuTrigger,
};

#[component]
pub fn ContextMenuDemo() -> Element {
    let mut show_bookmarks = use_signal(|| CheckedState::Checked);
    let mut show_full_urls = use_signal(|| CheckedState::Unchecked);
    let mut person = use_signal(|| "pedro".to_string());

    rsx! {
        ContextMenu {
            ContextMenuTrigger {
                class: "flex aspect-video w-full max-w-xs items-center justify-center rounded-xl border border-dashed text-sm",
                span {
                    class: "pointer-coarse:hidden",
                    "Right click here"
                }
                span {
                    class: "hidden pointer-coarse:inline-block",
                    "Long press here"
                }
            }
            ContextMenuContent {
                class: "w-48",
                ContextMenuGroup {
                    ContextMenuItem {
                        "Back"
                        ContextMenuShortcut { "⌘[" }
                    }
                    ContextMenuItem {
                        disabled: true,
                        "Forward"
                        ContextMenuShortcut { "⌘]" }
                    }
                    ContextMenuItem {
                        "Reload"
                        ContextMenuShortcut { "⌘R" }
                    }
                    ContextMenuSub {
                        ContextMenuSubTrigger { "More Tools" }
                        ContextMenuSubContent {
                            class: "w-44",
                            ContextMenuGroup {
                                ContextMenuItem { "Save Page..." }
                                ContextMenuItem { "Create Shortcut..." }
                                ContextMenuItem { "Name Window..." }
                            }
                            ContextMenuSeparator {}
                            ContextMenuGroup {
                                ContextMenuItem { "Developer Tools" }
                            }
                            ContextMenuSeparator {}
                            ContextMenuGroup {
                                ContextMenuItem {
                                    variant: ContextMenuItemVariant::Destructive,
                                    "Delete"
                                }
                            }
                        }
                    }
                }
                ContextMenuSeparator {}
                ContextMenuGroup {
                    ContextMenuCheckboxItem {
                        checked: Some(show_bookmarks()),
                        on_checked_change: move |next: CheckedState| show_bookmarks.set(next),
                        "Show Bookmarks"
                    }
                    ContextMenuCheckboxItem {
                        checked: Some(show_full_urls()),
                        on_checked_change: move |next: CheckedState| show_full_urls.set(next),
                        "Show Full URLs"
                    }
                }
                ContextMenuSeparator {}
                ContextMenuGroup {
                    ContextMenuRadioGroup {
                        value: person(),
                        on_value_change: move |val: String| person.set(val),
                        ContextMenuLabel { "People" }
                        ContextMenuRadioItem {
                            value: "pedro",
                            "Pedro Duarte"
                        }
                        ContextMenuRadioItem {
                            value: "colm",
                            "Colm Tuite"
                        }
                    }
                }
            }
        }
    }
}
