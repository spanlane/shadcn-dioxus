use dioxus::prelude::*;
use shadcn_dioxus::{
    CheckedState, ContextMenu, ContextMenuCheckboxItem, ContextMenuContent, ContextMenuGroup,
    ContextMenuTrigger,
};

#[component]
pub fn ContextMenuCheckboxes() -> Element {
    let mut show_bookmarks = use_signal(|| CheckedState::Checked);
    let mut show_urls = use_signal(|| CheckedState::Unchecked);
    let mut show_devtools = use_signal(|| CheckedState::Checked);

    rsx! {
        ContextMenu {
            ContextMenuTrigger {
                class: "flex aspect-video w-full max-w-xs items-center justify-center rounded-xl border border-dashed text-sm",
                span { class: "pointer-coarse:hidden", "Right click here" }
                span { class: "hidden pointer-coarse:inline-block", "Long press here" }
            }
            ContextMenuContent {
                ContextMenuGroup {
                    ContextMenuCheckboxItem {
                        checked: Some(show_bookmarks()),
                        on_checked_change: move |next| show_bookmarks.set(next),
                        "Show Bookmarks Bar"
                    }
                    ContextMenuCheckboxItem {
                        checked: Some(show_urls()),
                        on_checked_change: move |next| show_urls.set(next),
                        "Show Full URLs"
                    }
                    ContextMenuCheckboxItem {
                        checked: Some(show_devtools()),
                        on_checked_change: move |next| show_devtools.set(next),
                        "Show Developer Tools"
                    }
                }
            }
        }
    }
}
