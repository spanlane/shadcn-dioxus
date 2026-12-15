use dioxus::prelude::*;
use shadcn_dioxus::{CheckedState, Menubar};

#[component]
pub fn MenubarCheckbox() -> Element {
    let mut bookmarks_bar = use_signal(|| CheckedState::Unchecked);
    let mut full_urls = use_signal(|| CheckedState::Checked);
    let mut strikethrough = use_signal(|| CheckedState::Checked);
    let mut code = use_signal(|| CheckedState::Unchecked);
    let mut superscript = use_signal(|| CheckedState::Unchecked);

    rsx! {
        Menubar::Root { class: "w-72",
            Menubar::Menu { value: "view",
                Menubar::Trigger { "View" }
                Menubar::Content { class: "w-64",
                    Menubar::CheckboxItem {
                        checked: Some(bookmarks_bar()),
                        on_checked_change: move |next| bookmarks_bar.set(next),
                        "Always Show Bookmarks Bar"
                    }
                    Menubar::CheckboxItem {
                        checked: Some(full_urls()),
                        on_checked_change: move |next| full_urls.set(next),
                        "Always Show Full URLs"
                    }
                    Menubar::Separator {}
                    Menubar::Item { inset: true,
                        "Reload"
                        Menubar::Shortcut { "⌘R" }
                    }
                    Menubar::Item { disabled: true, inset: true,
                        "Force Reload"
                        Menubar::Shortcut { "⇧⌘R" }
                    }
                }
            }
            Menubar::Menu { value: "format",
                Menubar::Trigger { "Format" }
                Menubar::Content {
                    Menubar::CheckboxItem {
                        checked: Some(strikethrough()),
                        on_checked_change: move |next| strikethrough.set(next),
                        "Strikethrough"
                    }
                    Menubar::CheckboxItem {
                        checked: Some(code()),
                        on_checked_change: move |next| code.set(next),
                        "Code"
                    }
                    Menubar::CheckboxItem {
                        checked: Some(superscript()),
                        on_checked_change: move |next| superscript.set(next),
                        "Superscript"
                    }
                }
            }
        }
    }
}
