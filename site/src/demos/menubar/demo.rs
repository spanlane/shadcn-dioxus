use dioxus::prelude::*;
use shadcn_dioxus::{
    CheckedState, Menubar, MenubarCheckboxItem, MenubarContent, MenubarGroup, MenubarItem,
    MenubarMenu, MenubarRadioGroup, MenubarRadioItem, MenubarSeparator, MenubarShortcut,
    MenubarSub, MenubarSubContent, MenubarSubTrigger, MenubarTrigger,
};

#[component]
pub fn MenubarDemo() -> Element {
    let mut bookmarks_bar = use_signal(|| CheckedState::Unchecked);
    let mut full_urls = use_signal(|| CheckedState::Checked);
    let mut profile = use_signal(|| "benoit".to_string());

    rsx! {
        Menubar { class: "w-72",
            MenubarMenu { value: "file",
                MenubarTrigger { "File" }
                MenubarContent {
                    MenubarGroup {
                        MenubarItem {
                            "New Tab"
                            MenubarShortcut { "⌘T" }
                        }
                        MenubarItem {
                            "New Window"
                            MenubarShortcut { "⌘N" }
                        }
                        MenubarItem { disabled: true, "New Incognito Window" }
                    }
                    MenubarSeparator {}
                    MenubarGroup {
                        MenubarSub {
                            MenubarSubTrigger { "Share" }
                            MenubarSubContent {
                                MenubarGroup {
                                    MenubarItem { "Email link" }
                                    MenubarItem { "Messages" }
                                    MenubarItem { "Notes" }
                                }
                            }
                        }
                    }
                    MenubarSeparator {}
                    MenubarGroup {
                        MenubarItem {
                            "Print..."
                            MenubarShortcut { "⌘P" }
                        }
                    }
                }
            }
            MenubarMenu { value: "edit",
                MenubarTrigger { "Edit" }
                MenubarContent {
                    MenubarGroup {
                        MenubarItem {
                            "Undo"
                            MenubarShortcut { "⌘Z" }
                        }
                        MenubarItem {
                            "Redo"
                            MenubarShortcut { "⇧⌘Z" }
                        }
                    }
                    MenubarSeparator {}
                    MenubarGroup {
                        MenubarSub {
                            MenubarSubTrigger { "Find" }
                            MenubarSubContent {
                                MenubarGroup {
                                    MenubarItem { "Search the web" }
                                }
                                MenubarSeparator {}
                                MenubarGroup {
                                    MenubarItem { "Find..." }
                                    MenubarItem { "Find Next" }
                                    MenubarItem { "Find Previous" }
                                }
                            }
                        }
                    }
                    MenubarSeparator {}
                    MenubarGroup {
                        MenubarItem { "Cut" }
                        MenubarItem { "Copy" }
                        MenubarItem { "Paste" }
                    }
                }
            }
            MenubarMenu { value: "view",
                MenubarTrigger { "View" }
                MenubarContent { class: "w-44",
                    MenubarGroup {
                        MenubarCheckboxItem {
                            checked: Some(bookmarks_bar()),
                            on_checked_change: move |next| bookmarks_bar.set(next),
                            "Bookmarks Bar"
                        }
                        MenubarCheckboxItem {
                            checked: Some(full_urls()),
                            on_checked_change: move |next| full_urls.set(next),
                            "Full URLs"
                        }
                    }
                    MenubarSeparator {}
                    MenubarGroup {
                        MenubarItem { inset: true,
                            "Reload"
                            MenubarShortcut { "⌘R" }
                        }
                        MenubarItem { disabled: true, inset: true,
                            "Force Reload"
                            MenubarShortcut { "⇧⌘R" }
                        }
                    }
                    MenubarSeparator {}
                    MenubarGroup {
                        MenubarItem { inset: true, "Toggle Fullscreen" }
                    }
                    MenubarSeparator {}
                    MenubarGroup {
                        MenubarItem { inset: true, "Hide Sidebar" }
                    }
                }
            }
            MenubarMenu { value: "profiles",
                MenubarTrigger { "Profiles" }
                MenubarContent {
                    MenubarRadioGroup {
                        value: Some(profile()),
                        on_value_change: move |next| profile.set(next),
                        MenubarRadioItem { value: "andy", "Andy" }
                        MenubarRadioItem { value: "benoit", "Benoit" }
                        MenubarRadioItem { value: "luis", "Luis" }
                    }
                    MenubarSeparator {}
                    MenubarGroup {
                        MenubarItem { inset: true, "Edit..." }
                    }
                    MenubarSeparator {}
                    MenubarGroup {
                        MenubarItem { inset: true, "Add Profile..." }
                    }
                }
            }
        }
    }
}
