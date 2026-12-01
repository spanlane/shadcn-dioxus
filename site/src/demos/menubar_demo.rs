use dioxus::prelude::*;
use shadcn_dioxus::{
    CheckedState, Menubar, MenubarCheckboxItem, MenubarContent, MenubarItem, MenubarMenu,
    MenubarRadioGroup, MenubarRadioItem, MenubarSeparator, MenubarShortcut, MenubarSub,
    MenubarSubContent, MenubarSubTrigger, MenubarTrigger,
};

#[component]
pub fn MenubarDemo() -> Element {
    let mut show_bookmarks = use_signal(|| CheckedState::Checked);
    let mut show_full_urls = use_signal(|| CheckedState::Unchecked);
    let mut profile = use_signal(|| "benoit".to_string());

    rsx! {
        Menubar {
            MenubarMenu {
                value: "file",
                MenubarTrigger { "File" }
                MenubarContent {
                    MenubarItem {
                        "New Tab"
                        MenubarShortcut { "⌘T" }
                    }
                    MenubarItem {
                        "New Window"
                        MenubarShortcut { "⌘N" }
                    }
                    MenubarItem {
                        disabled: true,
                        "New Incognito Window"
                    }
                    MenubarSeparator {}
                    MenubarSub {
                        MenubarSubTrigger { "Share" }
                        MenubarSubContent {
                            MenubarItem { "Email link" }
                            MenubarItem { "Messages" }
                            MenubarItem { "Notes" }
                        }
                    }
                    MenubarSeparator {}
                    MenubarItem {
                        "Print..."
                        MenubarShortcut { "⌘P" }
                    }
                }
            }
            MenubarMenu {
                value: "edit",
                MenubarTrigger { "Edit" }
                MenubarContent {
                    MenubarItem {
                        "Undo"
                        MenubarShortcut { "⌘Z" }
                    }
                    MenubarItem {
                        "Redo"
                        MenubarShortcut { "⇧⌘Z" }
                    }
                    MenubarSeparator {}
                    MenubarItem { "Cut" }
                    MenubarItem { "Copy" }
                    MenubarItem { "Paste" }
                }
            }
            MenubarMenu {
                value: "view",
                MenubarTrigger { "View" }
                MenubarContent {
                    MenubarCheckboxItem {
                        checked: Some(show_bookmarks()),
                        on_checked_change: move |next: CheckedState| show_bookmarks.set(next),
                        "Always Show Bookmarks Bar"
                    }
                    MenubarCheckboxItem {
                        checked: Some(show_full_urls()),
                        on_checked_change: move |next: CheckedState| show_full_urls.set(next),
                        "Always Show Full URLs"
                    }
                    MenubarSeparator {}
                    MenubarItem {
                        inset: true,
                        "Reload"
                        MenubarShortcut { "⌘R" }
                    }
                    MenubarItem {
                        inset: true,
                        "Toggle Fullscreen"
                    }
                }
            }
            MenubarMenu {
                value: "profiles",
                MenubarTrigger { "Profiles" }
                MenubarContent {
                    MenubarRadioGroup {
                        value: profile(),
                        on_value_change: move |val: String| profile.set(val),
                        MenubarRadioItem { value: "andy", "Andy" }
                        MenubarRadioItem { value: "benoit", "Benoit" }
                        MenubarRadioItem { value: "luis", "Luis" }
                    }
                }
            }
        }
    }
}
