use dioxus::prelude::*;
use dioxus_icons::lucide::{CreditCard, Settings, User};
use shadcn_dioxus::{Button, ButtonVariant, Command};

#[component]
pub fn CommandShortcuts() -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        div {
            class: "flex flex-col gap-4",
            Button {
                variant: ButtonVariant::Outline,
                class: "w-fit",
                on_click: move |_| open.set(true),
                "Open Menu"
            }
            Command::Dialog {
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                Command::Root {
                    label: "Settings shortcuts",
                    Command::Input { placeholder: "Type a command or search..." }
                    Command::List {
                        Command::Empty { "No results found." }
                        Command::Group {
                            heading: "Settings",
                            Command::Item {
                                value: "profile",
                                on_select: move |_: ()| open.set(false),
                                User { class: "size-4", "aria-hidden": "true" }
                                span { "Profile" }
                                Command::Shortcut { "⌘P" }
                            }
                            Command::Item {
                                value: "billing",
                                on_select: move |_: ()| open.set(false),
                                CreditCard { class: "size-4", "aria-hidden": "true" }
                                span { "Billing" }
                                Command::Shortcut { "⌘B" }
                            }
                            Command::Item {
                                value: "settings",
                                on_select: move |_: ()| open.set(false),
                                Settings { class: "size-4", "aria-hidden": "true" }
                                span { "Settings" }
                                Command::Shortcut { "⌘S" }
                            }
                        }
                    }
                }
            }
        }
    }
}
