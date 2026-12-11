use dioxus::prelude::*;
use shadcn_dioxus::{
    ContextMenu, ContextMenuContent, ContextMenuGroup, ContextMenuItem, ContextMenuSide,
    ContextMenuTrigger,
};

const SIDES: &[(ContextMenuSide, &str)] = &[
    (ContextMenuSide::Top, "top"),
    (ContextMenuSide::Right, "right"),
    (ContextMenuSide::Bottom, "bottom"),
    (ContextMenuSide::Left, "left"),
];

#[component]
pub fn ContextMenuSides() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-sm grid-cols-2 gap-4",
            for (side, label) in SIDES.iter().copied() {
                ContextMenu {
                    key: "{label}",
                    ContextMenuTrigger {
                        class: "flex aspect-video w-full max-w-xs items-center justify-center rounded-xl border border-dashed text-sm",
                        span { class: "pointer-coarse:hidden", "Right click ({label})" }
                        span { class: "hidden pointer-coarse:inline-block", "Long press ({label})" }
                    }
                    ContextMenuContent {
                        side: Some(side),
                        ContextMenuGroup {
                            ContextMenuItem { "Back" }
                            ContextMenuItem { "Forward" }
                            ContextMenuItem { "Reload" }
                        }
                    }
                }
            }
        }
    }
}
