use dioxus::prelude::*;
use shadcn_dioxus::Kbd;

#[component]
pub fn KbdDemo() -> Element {
    rsx! {
        div {
            class: "flex flex-col items-center gap-4",
            Kbd::Group {
                Kbd::Root { "⌘" }
                Kbd::Root { "⇧" }
                Kbd::Root { "⌥" }
                Kbd::Root { "⌃" }
            }
            Kbd::Group {
                Kbd::Root { "Ctrl" }
                span { "+" }
                Kbd::Root { "B" }
            }
        }
    }
}
