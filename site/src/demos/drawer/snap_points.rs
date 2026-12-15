use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Drawer, DrawerSnapPoint};

#[component]
pub fn DrawerSnapPoints() -> Element {
    let snap_points = vec![DrawerSnapPoint::Rem(31.0), DrawerSnapPoint::Fraction(1.0)];

    rsx! {
        Drawer::Root {
            snap_points: snap_points,
            show_swipe_handle: true,
            Drawer::Trigger {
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
            Drawer::Content {
                Drawer::Header {
                    Drawer::Title { "Snap points" }
                    Drawer::Description {
                        "Drag the drawer to snap between a compact peek and a near full-height view."
                    }
                }
                div {
                    class: "flex-1 p-4",
                    div {
                        class: "rounded-2xl bg-muted group-data-[swipe-axis=x]/drawer-popup:size-full group-data-[swipe-axis=y]/drawer-popup:h-80 group-data-[swipe-axis=y]/drawer-popup:w-full",
                    }
                }
                Drawer::Footer {
                    Drawer::Close {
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
