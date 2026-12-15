use dioxus::prelude::*;
use dioxus_icons::lucide::{CircleQuestionMark, File, Folder, Save, Settings, Trash};
use shadcn_dioxus::{Menubar, MenubarItemVariant};

#[component]
pub fn MenubarIcons() -> Element {
    rsx! {
        Menubar::Root { class: "w-72",
            Menubar::Menu { value: "file",
                Menubar::Trigger { "File" }
                Menubar::Content {
                    Menubar::Item {
                        File { class: "size-4", "aria-hidden": "true" }
                        "New File"
                        Menubar::Shortcut { "⌘N" }
                    }
                    Menubar::Item {
                        Folder { class: "size-4", "aria-hidden": "true" }
                        "Open Folder"
                    }
                    Menubar::Separator {}
                    Menubar::Item {
                        Save { class: "size-4", "aria-hidden": "true" }
                        "Save"
                        Menubar::Shortcut { "⌘S" }
                    }
                }
            }
            Menubar::Menu { value: "more",
                Menubar::Trigger { "More" }
                Menubar::Content {
                    Menubar::Group {
                        Menubar::Item {
                            Settings { class: "size-4", "aria-hidden": "true" }
                            "Settings"
                        }
                        Menubar::Item {
                            CircleQuestionMark { class: "size-4", "aria-hidden": "true" }
                            "Help"
                        }
                        Menubar::Separator {}
                        Menubar::Item { variant: MenubarItemVariant::Destructive,
                            Trash { class: "size-4", "aria-hidden": "true" }
                            "Delete"
                        }
                    }
                }
            }
        }
    }
}
