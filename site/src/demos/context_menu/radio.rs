use dioxus::prelude::*;
use shadcn_dioxus::{
    ContextMenu, ContextMenuContent, ContextMenuGroup, ContextMenuLabel, ContextMenuRadioGroup,
    ContextMenuRadioItem, ContextMenuSeparator, ContextMenuTrigger,
};

#[component]
pub fn ContextMenuRadio() -> Element {
    let mut user = use_signal(|| "pedro".to_string());
    let mut theme = use_signal(|| "light".to_string());

    rsx! {
        ContextMenu {
            ContextMenuTrigger {
                class: "flex aspect-video w-full max-w-xs items-center justify-center rounded-xl border border-dashed text-sm",
                span { class: "pointer-coarse:hidden", "Right click here" }
                span { class: "hidden pointer-coarse:inline-block", "Long press here" }
            }
            ContextMenuContent {
                ContextMenuGroup {
                    ContextMenuLabel { "People" }
                    ContextMenuRadioGroup {
                        value: user(),
                        on_value_change: move |next| user.set(next),
                        ContextMenuRadioItem { value: "pedro", "Pedro Duarte" }
                        ContextMenuRadioItem { value: "colm", "Colm Tuite" }
                    }
                }
                ContextMenuSeparator {}
                ContextMenuGroup {
                    ContextMenuLabel { "Theme" }
                    ContextMenuRadioGroup {
                        value: theme(),
                        on_value_change: move |next| theme.set(next),
                        ContextMenuRadioItem { value: "light", "Light" }
                        ContextMenuRadioItem { value: "dark", "Dark" }
                        ContextMenuRadioItem { value: "system", "System" }
                    }
                }
            }
        }
    }
}
