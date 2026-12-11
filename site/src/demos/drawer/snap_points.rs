use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Drawer, DrawerClose, DrawerContent, DrawerDescription,
    DrawerDirection, DrawerFooter, DrawerHeader, DrawerSnapPoint, DrawerTitle, DrawerTrigger,
};

#[component]
pub fn DrawerSnapPoints() -> Element {
    let snap_points = vec![
        DrawerSnapPoint::Pixels(340.0),
        DrawerSnapPoint::Fraction(0.75),
        DrawerSnapPoint::Fraction(1.0),
    ];
    let mut active_snap = use_signal(|| Some(DrawerSnapPoint::Pixels(340.0)));
    let current_label = active_snap()
        .map(|pt| pt.to_string())
        .unwrap_or_else(|| "None".to_string());

    rsx! {
        Drawer {
            direction: DrawerDirection::Bottom,
            snap_points: snap_points,
            active_snap_point: active_snap(),
            on_snap_point_change: move |next: Option<DrawerSnapPoint>| active_snap.set(next),
            DrawerTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open Snap Drawer"
                        }
                    }
                }),
            }
            DrawerContent {
                class: "h-full data-[vaul-drawer-direction=bottom]:max-h-[95vh]",
                div {
                    class: "mx-auto flex w-full max-w-sm flex-col",
                    DrawerHeader {
                        DrawerTitle { "Snap Points" }
                        DrawerDescription {
                            "Drag the handle or use arrow keys on the handle to snap between heights. Active: {current_label}."
                        }
                    }
                    div {
                        class: "flex flex-wrap justify-center gap-2 px-4 pb-4",
                        for (label, point) in [
                            ("340px", DrawerSnapPoint::Pixels(340.0)),
                            ("75%", DrawerSnapPoint::Fraction(0.75)),
                            ("Full", DrawerSnapPoint::Fraction(1.0)),
                        ] {
                            Button {
                                key: "{label}",
                                variant: if active_snap() == Some(point) {
                                    ButtonVariant::Default
                                } else {
                                    ButtonVariant::Outline
                                },
                                size: ButtonSize::Sm,
                                on_click: move |_| active_snap.set(Some(point)),
                                "{label}"
                            }
                        }
                    }
                    DrawerFooter {
                        DrawerClose {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        attributes: attrs,
                                        "Close"
                                    }
                                }
                            }),
                        }
                    }
                }
            }
        }
    }
}
