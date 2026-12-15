use dioxus::prelude::*;
use dioxus_icons::lucide::{Calculator, Calendar, CreditCard, Settings, Smile, User};
use shadcn_dioxus::Command;

#[component]
pub fn CommandDemo() -> Element {
    let mut last_command = use_signal(|| "None".to_string());

    rsx! {
        div {
            class: "flex w-full max-w-sm flex-col gap-3",
            Command::Root {
                label: "Command Menu",
                class: "max-w-sm rounded-lg border",
                Command::Input {
                    placeholder: "Type a command or search...",
                }
                Command::List {
                    Command::Empty { "No results found." }
                    Command::Group {
                        heading: "Suggestions",
                        Command::Item {
                            value: "calendar",
                            on_select: move |_: ()| last_command.set("Calendar".to_string()),
                            Calendar { class: "size-4", "aria-hidden": "true" }
                            span { "Calendar" }
                        }
                        Command::Item {
                            value: "search-emoji",
                            on_select: move |_: ()| last_command.set("Search Emoji".to_string()),
                            Smile { class: "size-4", "aria-hidden": "true" }
                            span { "Search Emoji" }
                        }
                        Command::Item {
                            value: "calculator",
                            disabled: true,
                            Calculator { class: "size-4", "aria-hidden": "true" }
                            span { "Calculator" }
                        }
                    }
                    Command::Separator {}
                    Command::Group {
                        heading: "Settings",
                        Command::Item {
                            value: "profile",
                            on_select: move |_: ()| last_command.set("Profile".to_string()),
                            User { class: "size-4", "aria-hidden": "true" }
                            span { "Profile" }
                            Command::Shortcut { "⌘P" }
                        }
                        Command::Item {
                            value: "billing",
                            on_select: move |_: ()| last_command.set("Billing".to_string()),
                            CreditCard { class: "size-4", "aria-hidden": "true" }
                            span { "Billing" }
                            Command::Shortcut { "⌘B" }
                        }
                        Command::Item {
                            value: "settings",
                            on_select: move |_: ()| last_command.set("Settings".to_string()),
                            Settings { class: "size-4", "aria-hidden": "true" }
                            span { "Settings" }
                            Command::Shortcut { "⌘S" }
                        }
                    }
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                "Last command: {last_command}"
            }
        }
    }
}
