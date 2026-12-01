use dioxus::prelude::*;
use shadcn_dioxus::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList, CommandSeparator,
    CommandShortcut,
};

#[component]
pub fn CommandDemo() -> Element {
    let mut last_command = use_signal(|| "None".to_string());

    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-3",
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
                            "Calendar"
                        }
                        CommandItem {
                            value: "search-emoji",
                            on_select: move |_: ()| last_command.set("Search Emoji".to_string()),
                            "Search Emoji"
                        }
                        CommandItem {
                            value: "calculator",
                            disabled: true,
                            "Calculator"
                        }
                    }
                    CommandSeparator {}
                    CommandGroup {
                        heading: "Settings",
                        CommandItem {
                            value: "profile",
                            on_select: move |_: ()| last_command.set("Profile".to_string()),
                            "Profile"
                            CommandShortcut { "⌘P" }
                        }
                        CommandItem {
                            value: "billing",
                            on_select: move |_: ()| last_command.set("Billing".to_string()),
                            "Billing"
                            CommandShortcut { "⌘B" }
                        }
                        CommandItem {
                            value: "settings",
                            on_select: move |_: ()| last_command.set("Settings".to_string()),
                            "Settings"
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
