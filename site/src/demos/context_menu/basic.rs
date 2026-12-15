use dioxus::prelude::*;
use shadcn_dioxus::ContextMenu;

#[component]
pub fn ContextMenuBasic() -> Element {
    rsx! {
        ContextMenu::Root {
            ContextMenu::Trigger {
                class: "flex aspect-video w-full max-w-xs items-center justify-center rounded-xl border border-dashed text-sm",
                span { class: "pointer-coarse:hidden", "Right click here" }
                span { class: "hidden pointer-coarse:inline-block", "Long press here" }
            }
            ContextMenu::Content {
                ContextMenu::Group {
                    ContextMenu::Item { "Back" }
                    ContextMenu::Item { disabled: true, "Forward" }
                    ContextMenu::Item { "Reload" }
                }
            }
        }
    }
}
