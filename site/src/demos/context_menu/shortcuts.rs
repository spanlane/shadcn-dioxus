use dioxus::prelude::*;
use shadcn_dioxus::ContextMenu;

#[component]
pub fn ContextMenuShortcuts() -> Element {
    rsx! {
        ContextMenu::Root {
            ContextMenu::Trigger {
                class: "flex aspect-video w-full max-w-xs items-center justify-center rounded-xl border border-dashed text-sm",
                span { class: "pointer-coarse:hidden", "Right click here" }
                span { class: "hidden pointer-coarse:inline-block", "Long press here" }
            }
            ContextMenu::Content {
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
                }
                ContextMenu::Separator {}
                ContextMenu::Group {
                    ContextMenu::Item {
                        "Save"
                        ContextMenu::Shortcut { "⌘S" }
                    }
                    ContextMenu::Item {
                        "Save As..."
                        ContextMenu::Shortcut { "⇧⌘S" }
                    }
                }
            }
        }
    }
}
