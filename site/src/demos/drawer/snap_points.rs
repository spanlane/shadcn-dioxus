use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter,
    DrawerHeader, DrawerSnapPoint, DrawerTitle, DrawerTrigger,
};

#[component]
pub fn DrawerSnapPoints() -> Element {
    let snap_points = vec![DrawerSnapPoint::Rem(31.0), DrawerSnapPoint::Fraction(1.0)];

    rsx! {
        Drawer {
            snap_points: snap_points,
            show_swipe_handle: true,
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
                DrawerHeader {
                    DrawerTitle { "Snap points" }
                    DrawerDescription {
                        "Drag the drawer to snap between a compact peek and a near full-height view."
                    }
                }
                div {
                    class: "flex-1 p-4",
                    div {
                        class: "rounded-2xl bg-muted group-data-[swipe-axis=x]/drawer-popup:size-full group-data-[swipe-axis=y]/drawer-popup:h-80 group-data-[swipe-axis=y]/drawer-popup:w-full",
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
