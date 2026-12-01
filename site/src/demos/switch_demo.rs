use dioxus::prelude::*;
use shadcn_dioxus::{Label, Switch, SwitchSize};

#[component]
pub fn SwitchDemo() -> Element {
    let mut airplane_mode = use_signal(|| false);

    rsx! {
        div {
            class: "flex flex-col gap-4",
            div {
                class: "flex items-center gap-2",
                Switch {
                    id: "demo-airplane-mode",
                    checked: Some(airplane_mode()),
                    on_checked_change: move |next| airplane_mode.set(next),
                }
                Label {
                    r#for: "demo-airplane-mode",
                    "Airplane Mode"
                }
            }
            div {
                class: "flex items-center gap-2",
                Switch {
                    id: "demo-compact-switch",
                    size: SwitchSize::Sm,
                    default_checked: true,
                }
                Label {
                    r#for: "demo-compact-switch",
                    "Compact switch (small)"
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                if airplane_mode() {
                    "Airplane mode is enabled."
                } else {
                    "Airplane mode is disabled."
                }
            }
        }
    }
}
