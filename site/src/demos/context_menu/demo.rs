use dioxus::prelude::*;
use shadcn_dioxus::{CheckedState, ContextMenu, ContextMenuItemVariant};

#[component]
pub fn ContextMenuDemo() -> Element {
    let mut show_bookmarks = use_signal(|| CheckedState::Checked);
    let mut show_full_urls = use_signal(|| CheckedState::Unchecked);
    let mut person = use_signal(|| "pedro".to_string());

    rsx! {
        ContextMenu::Root {
            ContextMenu::Trigger {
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
            ContextMenu::Content {
                class: "w-48",
                ContextMenu::Group {
                    ContextMenu::Item {
                        "Back"
                        ContextMenu::Shortcut { "⌘[" }
                    }
                    ContextMenu::Item {
                        disabled: true,
                        "Forward"
                        ContextMenu::Shortcut { "⌘]" }
                    }
                    ContextMenu::Item {
                        "Reload"
                        ContextMenu::Shortcut { "⌘R" }
                    }
                    ContextMenu::Sub {
                        ContextMenu::SubTrigger { "More Tools" }
                        ContextMenu::SubContent {
                            class: "w-44",
                            ContextMenu::Group {
                                ContextMenu::Item { "Save Page..." }
                                ContextMenu::Item { "Create Shortcut..." }
                                ContextMenu::Item { "Name Window..." }
                            }
                            ContextMenu::Separator {}
                            ContextMenu::Group {
                                ContextMenu::Item { "Developer Tools" }
                            }
                            ContextMenu::Separator {}
                            ContextMenu::Group {
                                ContextMenu::Item {
                                    variant: ContextMenuItemVariant::Destructive,
                                    "Delete"
                                }
                            }
                        }
                    }
                }
                ContextMenu::Separator {}
                ContextMenu::Group {
                    ContextMenu::CheckboxItem {
                        checked: Some(show_bookmarks()),
                        on_checked_change: move |next: CheckedState| show_bookmarks.set(next),
                        "Show Bookmarks"
                    }
                    ContextMenu::CheckboxItem {
                        checked: Some(show_full_urls()),
                        on_checked_change: move |next: CheckedState| show_full_urls.set(next),
                        "Show Full URLs"
                    }
                }
                ContextMenu::Separator {}
                ContextMenu::Group {
                    ContextMenu::RadioGroup {
                        value: person(),
                        on_value_change: move |val: String| person.set(val),
                        ContextMenu::Label { "People" }
                        ContextMenu::RadioItem {
                            value: "pedro",
                            "Pedro Duarte"
                        }
                        ContextMenu::RadioItem {
                            value: "colm",
                            "Colm Tuite"
                        }
                    }
                }
            }
        }
    }
}
