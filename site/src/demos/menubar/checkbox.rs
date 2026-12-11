use dioxus::prelude::*;
use shadcn_dioxus::{
    CheckedState, Menubar, MenubarCheckboxItem, MenubarContent, MenubarItem, MenubarMenu,
    MenubarSeparator, MenubarShortcut, MenubarTrigger,
};

#[component]
pub fn MenubarCheckbox() -> Element {
    let mut bookmarks_bar = use_signal(|| CheckedState::Unchecked);
    let mut full_urls = use_signal(|| CheckedState::Checked);
    let mut strikethrough = use_signal(|| CheckedState::Checked);
    let mut code = use_signal(|| CheckedState::Unchecked);
    let mut superscript = use_signal(|| CheckedState::Unchecked);

    rsx! {
        Menubar { class: "w-72",
            MenubarMenu { value: "view",
                MenubarTrigger { "View" }
                MenubarContent { class: "w-64",
                    MenubarCheckboxItem {
                        checked: Some(bookmarks_bar()),
                        on_checked_change: move |next| bookmarks_bar.set(next),
                        "Always Show Bookmarks Bar"
                    }
                    MenubarCheckboxItem {
                        checked: Some(full_urls()),
                        on_checked_change: move |next| full_urls.set(next),
                        "Always Show Full URLs"
                    }
                    MenubarSeparator {}
                    MenubarItem { inset: true,
                        "Reload"
                        MenubarShortcut { "⌘R" }
                    }
                    MenubarItem { disabled: true, inset: true,
                        "Force Reload"
                        MenubarShortcut { "⇧⌘R" }
                    }
                }
            }
            MenubarMenu { value: "format",
                MenubarTrigger { "Format" }
                MenubarContent {
                    MenubarCheckboxItem {
                        checked: Some(strikethrough()),
                        on_checked_change: move |next| strikethrough.set(next),
                        "Strikethrough"
                    }
                    MenubarCheckboxItem {
                        checked: Some(code()),
                        on_checked_change: move |next| code.set(next),
                        "Code"
                    }
                    MenubarCheckboxItem {
                        checked: Some(superscript()),
                        on_checked_change: move |next| superscript.set(next),
                        "Superscript"
                    }
                }
            }
        }
    }
}
