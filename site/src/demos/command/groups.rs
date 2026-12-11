use dioxus::prelude::*;
use dioxus_icons::lucide::{Calculator, Calendar, CreditCard, Settings, Smile, User};
use shadcn_dioxus::{
    Button, ButtonVariant, Command, CommandDialog, CommandEmpty, CommandGroup, CommandInput,
    CommandItem, CommandList, CommandSeparator, CommandShortcut,
};

#[component]
pub fn CommandGroups() -> Element {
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
            CommandDialog {
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                Command {
                    label: "Grouped commands",
                    CommandInput { placeholder: "Type a command or search..." }
                    CommandList {
                        CommandEmpty { "No results found." }
                        CommandGroup {
                            heading: "Suggestions",
                            CommandItem {
                                value: "calendar",
                                on_select: move |_: ()| open.set(false),
                                Calendar { class: "size-4", "aria-hidden": "true" }
                                span { "Calendar" }
                            }
                            CommandItem {
                                value: "search-emoji",
                                on_select: move |_: ()| open.set(false),
                                Smile { class: "size-4", "aria-hidden": "true" }
                                span { "Search Emoji" }
                            }
                            CommandItem {
                                value: "calculator",
                                on_select: move |_: ()| open.set(false),
                                Calculator { class: "size-4", "aria-hidden": "true" }
                                span { "Calculator" }
                            }
                        }
                        CommandSeparator {}
                        CommandGroup {
                            heading: "Settings",
                            CommandItem {
                                value: "profile",
                                on_select: move |_: ()| open.set(false),
                                User { class: "size-4", "aria-hidden": "true" }
                                span { "Profile" }
                                CommandShortcut { "⌘P" }
                            }
                            CommandItem {
                                value: "billing",
                                on_select: move |_: ()| open.set(false),
                                CreditCard { class: "size-4", "aria-hidden": "true" }
                                span { "Billing" }
                                CommandShortcut { "⌘B" }
                            }
                            CommandItem {
                                value: "settings",
                                on_select: move |_: ()| open.set(false),
                                Settings { class: "size-4", "aria-hidden": "true" }
                                span { "Settings" }
                                CommandShortcut { "⌘S" }
                            }
                        }
                    }
                }
            }
        }
    }
}
