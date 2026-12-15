use dioxus::prelude::*;
use shadcn_dioxus::{CheckedState, ContextMenu};

#[component]
pub fn ContextMenuCheckboxes() -> Element {
    let mut show_bookmarks = use_signal(|| CheckedState::Checked);
    let mut show_urls = use_signal(|| CheckedState::Unchecked);
    let mut show_devtools = use_signal(|| CheckedState::Checked);

    rsx! {
        ContextMenu::Root {
            ContextMenu::Trigger {
                class: "flex aspect-video w-full max-w-xs items-center justify-center rounded-xl border border-dashed text-sm",
                span { class: "pointer-coarse:hidden", "Right click here" }
                span { class: "hidden pointer-coarse:inline-block", "Long press here" }
            }
            ContextMenu::Content {
                ContextMenu::Group {
                    ContextMenu::CheckboxItem {
                        checked: Some(show_bookmarks()),
                        on_checked_change: move |next| show_bookmarks.set(next),
                        "Show Bookmarks Bar"
                    }
                    ContextMenu::CheckboxItem {
                        checked: Some(show_urls()),
                        on_checked_change: move |next| show_urls.set(next),
                        "Show Full URLs"
                    }
                    ContextMenu::CheckboxItem {
                        checked: Some(show_devtools()),
                        on_checked_change: move |next| show_devtools.set(next),
                        "Show Developer Tools"
                    }
                }
            }
        }
    }
}
