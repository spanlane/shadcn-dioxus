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
        div {
            class: "flex flex-col items-center gap-3",
            ContextMenu {
                ContextMenuTrigger {
                    class: "flex h-[150px] w-[300px] items-center justify-center rounded-md border border-dashed text-sm text-muted-foreground",
                    "Right click here"
                }
                ContextMenuContent {
                    class: "w-56",
                    ContextMenuGroup {
                        ContextMenuItem {
                            inset: true,
                            "Back"
                            ContextMenuShortcut { "⌘[" }
                        }
                        ContextMenuItem {
                            inset: true,
                            disabled: true,
                            "Forward"
                            ContextMenuShortcut { "⌘]" }
                        }
                        ContextMenuItem {
                            inset: true,
                            "Reload"
                            ContextMenuShortcut { "⌘R" }
                        }
                        ContextMenuSub {
                            ContextMenuSubTrigger {
                                inset: true,
                                "More Tools"
                            }
                            ContextMenuSubContent {
                                class: "w-44",
                                ContextMenuItem { "Save Page As..." }
                                ContextMenuItem { "Create Shortcut..." }
                                ContextMenuSeparator {}
                                ContextMenuItem { "Developer Tools" }
                            }
                        }
                    }
                    ContextMenuSeparator {}
                    ContextMenuCheckboxItem {
                        checked: Some(show_bookmarks()),
                        on_checked_change: move |next: CheckedState| show_bookmarks.set(next),
                        "Show Bookmarks Bar"
                        ContextMenuShortcut { "⌘⇧B" }
                    }
                    ContextMenuCheckboxItem {
                        checked: Some(show_full_urls()),
                        on_checked_change: move |next: CheckedState| show_full_urls.set(next),
                        "Show Full URLs"
                    }
                    ContextMenuSeparator {}
                    ContextMenuRadioGroup {
                        value: person(),
                        on_value_change: move |val: String| person.set(val),
                        ContextMenuLabel {
                            inset: true,
                            "People"
                        }
                        ContextMenuRadioItem {
                            value: "pedro",
                            "Pedro Duarte"
                        }
                        ContextMenuRadioItem {
                            value: "colm",
                            "Colm Tuite"
                        }
                    }
                    ContextMenuSeparator {}
                    ContextMenuItem {
                        inset: true,
                        variant: ContextMenuItemVariant::Destructive,
                        "Delete"
                        ContextMenuShortcut { "⌘⌫" }
                    }
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                "Selected profile: {person}"
            }
        }
    }
}
