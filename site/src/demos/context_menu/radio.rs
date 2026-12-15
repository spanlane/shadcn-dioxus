use dioxus::prelude::*;
use shadcn_dioxus::ContextMenu;

#[component]
pub fn ContextMenuRadio() -> Element {
    let mut user = use_signal(|| "pedro".to_string());
    let mut theme = use_signal(|| "light".to_string());

    rsx! {
        ContextMenu::Root {
            ContextMenu::Trigger {
                class: "flex aspect-video w-full max-w-xs items-center justify-center rounded-xl border border-dashed text-sm",
                span { class: "pointer-coarse:hidden", "Right click here" }
                span { class: "hidden pointer-coarse:inline-block", "Long press here" }
            }
            ContextMenu::Content {
                ContextMenu::Group {
                    ContextMenu::Label { "People" }
                    ContextMenu::RadioGroup {
                        value: user(),
                        on_value_change: move |next| user.set(next),
                        ContextMenu::RadioItem { value: "pedro", "Pedro Duarte" }
                        ContextMenu::RadioItem { value: "colm", "Colm Tuite" }
                    }
                }
                ContextMenu::Separator {}
                ContextMenu::Group {
                    ContextMenu::Label { "Theme" }
                    ContextMenu::RadioGroup {
                        value: theme(),
                        on_value_change: move |next| theme.set(next),
                        ContextMenu::RadioItem { value: "light", "Light" }
                        ContextMenu::RadioItem { value: "dark", "Dark" }
                        ContextMenu::RadioItem { value: "system", "System" }
                    }
                }
            }
        }
    }
}
