use dioxus::prelude::*;
use shadcn_dioxus::{
    Menubar, MenubarContent, MenubarItem, MenubarMenu, MenubarSeparator, MenubarShortcut,
    MenubarSub, MenubarSubContent, MenubarSubTrigger, MenubarTrigger,
};

#[component]
pub fn MenubarSubmenu() -> Element {
    rsx! {
        Menubar { class: "w-72",
            MenubarMenu { value: "file",
                MenubarTrigger { "File" }
                MenubarContent {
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
            MenubarMenu { value: "edit",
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
                    MenubarSub {
                        MenubarSubTrigger { "Find" }
                        MenubarSubContent {
                            MenubarItem { "Find..." }
                            MenubarItem { "Find Next" }
                            MenubarItem { "Find Previous" }
                        }
                    }
                    MenubarSeparator {}
                    MenubarItem { "Cut" }
                    MenubarItem { "Copy" }
                    MenubarItem { "Paste" }
                }
            }
        }
    }
}
