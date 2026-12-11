use dioxus::prelude::*;
use dioxus_icons::lucide::{Calculator, Calendar, CreditCard, Settings, Smile, User};
use shadcn_dioxus::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList, CommandSeparator,
    CommandShortcut,
};

#[component]
pub fn CommandDemo() -> Element {
    let mut last_command = use_signal(|| "None".to_string());

    rsx! {
        div {
            class: "flex w-full max-w-sm flex-col gap-3",
            Command {
                label: "Command Menu",
                class: "rounded-lg border shadow-md",
                CommandInput {
                    placeholder: "Type a command or search...",
                }
                CommandList {
                    CommandEmpty { "No results found." }
                    CommandGroup {
                        heading: "Suggestions",
                        CommandItem {
                            value: "calendar",
                            on_select: move |_: ()| last_command.set("Calendar".to_string()),
                            Calendar { class: "size-4", "aria-hidden": "true" }
                            span { "Calendar" }
                        }
                        CommandItem {
                            value: "search-emoji",
                            on_select: move |_: ()| last_command.set("Search Emoji".to_string()),
                            Smile { class: "size-4", "aria-hidden": "true" }
                            span { "Search Emoji" }
                        }
                        CommandItem {
                            value: "calculator",
                            disabled: true,
                            Calculator { class: "size-4", "aria-hidden": "true" }
                            span { "Calculator" }
                        }
                    }
                    CommandSeparator {}
                    CommandGroup {
                        heading: "Settings",
                        CommandItem {
                            value: "profile",
                            on_select: move |_: ()| last_command.set("Profile".to_string()),
                            User { class: "size-4", "aria-hidden": "true" }
                            span { "Profile" }
                            CommandShortcut { "⌘P" }
                        }
                        CommandItem {
                            value: "billing",
                            on_select: move |_: ()| last_command.set("Billing".to_string()),
                            CreditCard { class: "size-4", "aria-hidden": "true" }
                            span { "Billing" }
                            CommandShortcut { "⌘B" }
                        }
                        CommandItem {
                            value: "settings",
                            on_select: move |_: ()| last_command.set("Settings".to_string()),
                            Settings { class: "size-4", "aria-hidden": "true" }
                            span { "Settings" }
                            CommandShortcut { "⌘S" }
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
