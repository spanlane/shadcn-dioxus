use dioxus::prelude::*;
use dioxus_icons::lucide::{CircleQuestionMark, File, Folder, Save, Settings, Trash};
use shadcn_dioxus::{
    Menubar, MenubarContent, MenubarGroup, MenubarItem, MenubarItemVariant, MenubarMenu,
    MenubarSeparator, MenubarShortcut, MenubarTrigger,
};

#[component]
pub fn MenubarIcons() -> Element {
    rsx! {
        Menubar { class: "w-72",
            MenubarMenu { value: "file",
                MenubarTrigger { "File" }
                MenubarContent {
                    MenubarItem {
                        File { class: "size-4", "aria-hidden": "true" }
                        "New File"
                        MenubarShortcut { "⌘N" }
                    }
                    MenubarItem {
                        Folder { class: "size-4", "aria-hidden": "true" }
                        "Open Folder"
                    }
                    MenubarSeparator {}
                    MenubarItem {
                        Save { class: "size-4", "aria-hidden": "true" }
                        "Save"
                        MenubarShortcut { "⌘S" }
                    }
                }
            }
            MenubarMenu { value: "more",
                MenubarTrigger { "More" }
                MenubarContent {
                    MenubarGroup {
                        MenubarItem {
                            Settings { class: "size-4", "aria-hidden": "true" }
                            "Settings"
                        }
                        MenubarItem {
                            CircleQuestionMark { class: "size-4", "aria-hidden": "true" }
                            "Help"
                        }
                        MenubarSeparator {}
                        MenubarItem { variant: MenubarItemVariant::Destructive,
                            Trash { class: "size-4", "aria-hidden": "true" }
                            "Delete"
                        }
                    }
                }
            }
        }
    }
}
