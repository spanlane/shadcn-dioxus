use dioxus::prelude::*;
use shadcn_dioxus::Menubar;

#[component]
pub fn MenubarSubmenu() -> Element {
    rsx! {
        Menubar::Root { class: "w-72",
            Menubar::Menu { value: "file",
                Menubar::Trigger { "File" }
                Menubar::Content {
                    Menubar::Sub {
                        Menubar::SubTrigger { "Share" }
                        Menubar::SubContent {
                            Menubar::Item { "Email link" }
                            Menubar::Item { "Messages" }
                            Menubar::Item { "Notes" }
                        }
                    }
                    Menubar::Separator {}
                    Menubar::Item {
                        "Print..."
                        Menubar::Shortcut { "⌘P" }
                    }
                }
            }
            Menubar::Menu { value: "edit",
                Menubar::Trigger { "Edit" }
                Menubar::Content {
                    Menubar::Item {
                        "Undo"
                        Menubar::Shortcut { "⌘Z" }
                    }
                    Menubar::Item {
                        "Redo"
                        Menubar::Shortcut { "⇧⌘Z" }
                    }
                    Menubar::Separator {}
                    Menubar::Sub {
                        Menubar::SubTrigger { "Find" }
                        Menubar::SubContent {
                            Menubar::Item { "Find..." }
                            Menubar::Item { "Find Next" }
                            Menubar::Item { "Find Previous" }
                        }
                    }
                    Menubar::Separator {}
                    Menubar::Item { "Cut" }
                    Menubar::Item { "Copy" }
                    Menubar::Item { "Paste" }
                }
            }
        }
    }
}
