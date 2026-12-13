use std::time::Duration;

use dioxus::prelude::*;
use monoxus::foundation::overlay::PlacementSide;
use shadcn_dioxus::{
    Button, ButtonVariant, Toast, ToastArrow, ToastClose, ToastContent, ToastDescription, ToastId,
    ToastOptions, ToastPortal, ToastPositioner, ToastPositionerConfig, ToastProvider, ToastTitle,
    ToastUpdate, ToastViewport, create_toast_manager, use_toast_manager,
};

#[component]
fn AnchoredToastList() -> Element {
    let manager = use_toast_manager();
    let store_sig = manager.store_signal();
    let toasts = store_sig.read().toasts.clone();

    rsx! {
        for item in toasts {
            {
                let item_id = item.id;
                rsx! {
                    ToastPositioner {
                        key: "{item_id.0}",
                        id: format!("anchored-toast-positioner-{}", item_id.0),
                        toast_id: item_id,
                        Toast {
                            id: item_id,
                            toast_type: item.toast_type,
                            phase: item.phase,
                            dismissible: false,
                            content_generation: item.content_generation,
                            class: "relative right-auto bottom-auto h-auto w-max max-w-xs origin-(--transform-origin) rounded-lg [transform:none]",
                            ToastArrow {
                                id: format!("anchored-toast-arrow-{}", item_id.0),
                                class: "data-uncentered:opacity-80",
                            }
                            ToastContent {
                                class: "gap-2 px-3 py-2",
                                div {
                                    class: "flex min-w-0 flex-1 flex-col gap-0.5",
                                    ToastTitle {}
                                    ToastDescription {}
                                }
                                ToastClose {}
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ToastAnchored() -> Element {
    let manager = use_hook(create_toast_manager);
    let mut show_anchor = use_signal(|| true);
    let mut disable_tracking = use_signal(|| false);
    let mut current_side = use_signal(|| PlacementSide::Top);
    let mut last_toast_id = use_signal(|| None::<ToastId>);

    let mgr_open = manager.clone();
    let mgr_reposition = manager.clone();
    let mgr_clear = manager.clone();

    rsx! {
        ToastProvider {
            toast_manager: Some(manager),
            timeout: Some(Duration::ZERO),
            div {
                class: "flex flex-wrap items-center gap-2",
                if show_anchor() {
                    Button {
                        id: "toast-anchored-trigger",
                        variant: ButtonVariant::Outline,
                        on_click: move |_| {
                            let side = current_side();
                            let locked = disable_tracking();
                            let id = mgr_open.add(
                                "Copied to clipboard",
                                Some(
                                    ToastOptions::new()
                                        .with_description("Anchored to trigger button.")
                                        .with_positioner_props(
                                            ToastPositionerConfig::new()
                                                .with_anchor("toast-anchored-trigger")
                                                .with_side(side)
                                                .with_side_offset(8.0)
                                                .with_disable_anchor_tracking(locked),
                                        ),
                                ),
                            );
                            last_toast_id.set(Some(id));
                        },
                        "Copy Link (Anchor)"
                    }
                }
                Button {
                    id: "toast-anchored-reposition",
                    variant: ButtonVariant::Secondary,
                    on_click: move |_| {
                        let next_side = match current_side() {
                            PlacementSide::Top => PlacementSide::Bottom,
                            PlacementSide::Bottom => PlacementSide::Right,
                            PlacementSide::Right => PlacementSide::Left,
                            PlacementSide::Left
                            | PlacementSide::InlineStart
                            | PlacementSide::InlineEnd => PlacementSide::Top,
                        };
                        current_side.set(next_side);
                        if let Some(tid) = last_toast_id() {
                            let locked = disable_tracking();
                            let _ = mgr_reposition.update(
                                tid,
                                ToastUpdate::new()
                                    .with_title("Repositioned toast")
                                    .with_description(format!("Updated side to {next_side:?}."))
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("toast-anchored-trigger")
                                            .with_side(next_side)
                                            .with_side_offset(10.0)
                                            .with_disable_anchor_tracking(locked),
                                    ),
                            );
                        }
                    },
                    "Reposition (update)"
                }
                Button {
                    id: "toast-anchored-toggle-anchor",
                    variant: ButtonVariant::Ghost,
                    on_click: move |_| show_anchor.toggle(),
                    if show_anchor() {
                        "Unmount Anchor"
                    } else {
                        "Mount Anchor"
                    }
                }
                Button {
                    id: "toast-anchored-toggle-tracking",
                    variant: ButtonVariant::Ghost,
                    on_click: move |_| disable_tracking.toggle(),
                    if disable_tracking() {
                        "Tracking: Locked"
                    } else {
                        "Tracking: Live"
                    }
                }
                Button {
                    id: "toast-anchored-clear",
                    variant: ButtonVariant::Ghost,
                    on_click: move |_| {
                        mgr_clear.close(None);
                        last_toast_id.set(None);
                    },
                    "Clear"
                }
            }
            ToastPortal {
                ToastViewport {
                    class: "pointer-events-none fixed inset-0 z-50 m-0 max-w-none sm:right-0 sm:left-0",
                    children: Some(rsx! {
                        AnchoredToastList {}
                    }),
                }
            }
        }
    }
}
