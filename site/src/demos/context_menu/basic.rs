use dioxus::prelude::*;
use shadcn_dioxus::{
    ContextMenu, ContextMenuContent, ContextMenuGroup, ContextMenuItem, ContextMenuTrigger,
};

#[component]
pub fn ContextMenuBasic() -> Element {
    rsx! {
        ContextMenu {
            ContextMenuTrigger {
                class: "flex aspect-video w-full max-w-xs items-center justify-center rounded-xl border border-dashed text-sm",
                span { class: "pointer-coarse:hidden", "Right click here" }
                span { class: "hidden pointer-coarse:inline-block", "Long press here" }
            }
            ContextMenuContent {
                ContextMenuGroup {
                    ContextMenuItem { "Back" }
                    ContextMenuItem { disabled: true, "Forward" }
                    ContextMenuItem { "Reload" }
                }
            }
        }
    }
}
