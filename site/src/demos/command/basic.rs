use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Command, CommandDialog, CommandEmpty, CommandGroup, CommandInput,
    CommandItem, CommandList,
};

#[component]
pub fn CommandBasic() -> Element {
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
                    label: "Basic command menu",
                    CommandInput { placeholder: "Type a command or search..." }
                    CommandList {
                        CommandEmpty { "No results found." }
                        CommandGroup {
                            heading: "Suggestions",
                            CommandItem {
                                value: "calendar",
                                on_select: move |_: ()| open.set(false),
                                "Calendar"
                            }
                            CommandItem {
                                value: "search-emoji",
                                on_select: move |_: ()| open.set(false),
                                "Search Emoji"
                            }
                            CommandItem {
                                value: "calculator",
                                on_select: move |_: ()| open.set(false),
                                "Calculator"
                            }
                        }
                    }
                }
            }
        }
    }
}
