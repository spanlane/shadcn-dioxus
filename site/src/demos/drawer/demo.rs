use dioxus::prelude::*;
use shadcn_dioxus::sonner::{ToastOptions, toast};
use shadcn_dioxus::{
    Badge, BadgeVariant, Button, ButtonVariant, Drawer, DrawerClose, DrawerContent,
    DrawerDescription, DrawerFooter, DrawerHeader, DrawerSwipeDirection, DrawerTitle,
    DrawerTrigger, Field, FieldContent, FieldDescription, FieldLabel, FieldOrientation, FieldTitle,
    RadioGroup, RadioGroupItem, use_is_mobile,
};

struct DeliveryTime {
    value: &'static str,
    id: &'static str,
    label: &'static str,
    description: &'static str,
    badge: Option<&'static str>,
}

const DELIVERY_TIMES: &[DeliveryTime] = &[
    DeliveryTime {
        value: "asap",
        id: "delivery-asap",
        label: "Standard delivery",
        description: "25–35 min · Driver assigned now",
        badge: Some("Fastest"),
    },
    DeliveryTime {
        value: "5-00",
        id: "delivery-5-00",
        label: "5:00 PM – 5:15 PM",
        description: "Prep starts at 4:45 PM",
        badge: None,
    },
    DeliveryTime {
        value: "5-30",
        id: "delivery-5-30",
        label: "5:30 PM – 5:45 PM",
        description: "Good if you're heading home",
        badge: None,
    },
    DeliveryTime {
        value: "6-00",
        id: "delivery-6-00",
        label: "6:00 PM – 6:15 PM",
        description: "Most popular · High demand",
        badge: None,
    },
    DeliveryTime {
        value: "6-30",
        id: "delivery-6-30",
        label: "6:30 PM – 6:45 PM",
        description: "Last slot before kitchen closes",
        badge: None,
    },
];

#[component]
pub fn DrawerDemo() -> Element {
    let mut open = use_signal(|| false);
    let mut delivery_time = use_signal(|| "asap".to_string());
    let is_mobile = use_is_mobile();

    let swipe_direction = if is_mobile() {
        DrawerSwipeDirection::Down
    } else {
        DrawerSwipeDirection::Right
    };

    rsx! {
        Drawer {
            open: Some(open()),
            on_open_change: move |next: bool| open.set(next),
            show_swipe_handle: is_mobile(),
            swipe_direction: Some(swipe_direction),
            DrawerTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Secondary,
                            attributes: attrs,
                            "Open Drawer"
                        }
                    }
                }),
            }
            DrawerContent {
                DrawerHeader {
                    DrawerTitle { "Pick a delivery time" }
                    DrawerDescription {
                        "We'll prepare your order as soon as possible."
                    }
                }
                div {
                    class: "flex-1 overflow-y-auto p-4",
                    RadioGroup {
                        value: delivery_time(),
                        on_value_change: move |next: String| delivery_time.set(next),
                        class: "gap-2",
                        for time in DELIVERY_TIMES {
                            FieldLabel {
                                key: "{time.value}",
                                r#for: time.id,
                                has_field: true,
                                Field {
                                    orientation: FieldOrientation::Horizontal,
                                    has_content: true,
                                    FieldContent {
                                        FieldTitle {
                                            class: "flex items-center gap-2",
                                            "{time.label}"
                                            if let Some(badge) = time.badge {
                                                Badge {
                                                    variant: BadgeVariant::Secondary,
                                                    "{badge}"
                                                }
                                            }
                                        }
                                        FieldDescription { "{time.description}" }
                                    }
                                    RadioGroupItem {
                                        value: time.value,
                                        id: time.id,
                                    }
                                }
                            }
                        }
                    }
                }
                DrawerFooter {
                    Button {
                        class: "h-[34px]",
                        on_click: move |_| {
                            let current = delivery_time();
                            if let Some(selected) =
                                DELIVERY_TIMES.iter().find(|t| t.value == current)
                            {
                                open.set(false);
                                let _ = toast::message(
                                    "Delivery time confirmed",
                                    Some(ToastOptions {
                                        description: Some(selected.label.to_string()),
                                        ..Default::default()
                                    }),
                                );
                            }
                        },
                        "Confirm Delivery Time"
                    }
                    DrawerClose {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    attributes: attrs,
                                    "Cancel"
                                }
                            }
                        }),
                    }
                }
            }
        }
    }
}
