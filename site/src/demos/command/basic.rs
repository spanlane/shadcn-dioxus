use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Command};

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
            Command::Dialog {
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                Command::Root {
                    label: "Basic command menu",
                    Command::Input { placeholder: "Type a command or search..." }
                    Command::List {
                        Command::Empty { "No results found." }
                        Command::Group {
                            heading: "Suggestions",
                            Command::Item {
                                value: "calendar",
                                on_select: move |_: ()| open.set(false),
                                "Calendar"
                            }
                            Command::Item {
                                value: "search-emoji",
                                on_select: move |_: ()| open.set(false),
                                "Search Emoji"
                            }
                            Command::Item {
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
