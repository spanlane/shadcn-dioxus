use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Drawer, DrawerSwipeDirection, OverlayPayload, use_drawer_handle,
    use_drawer_payload,
};

#[derive(Clone, Debug, PartialEq)]
struct AccountDetailPayload {
    title: &'static str,
    summary: &'static str,
    tag: &'static str,
}

#[component]
fn DetachedDrawerBody() -> Element {
    let payload = use_drawer_payload::<AccountDetailPayload>();
    let (title, summary, tag) = match payload {
        Some(ref item) => (item.title, item.summary, item.tag),
        None => (
            "No payload selected",
            "Activate one of the external triggers or open imperatively.",
            "Idle",
        ),
    };

    rsx! {
        Drawer::Header {
            Drawer::Title { "{title}" }
            Drawer::Description { "{summary}" }
        }
        div {
            class: "flex-1 p-4",
            div {
                class: "rounded-lg border bg-muted/40 p-4 text-sm",
                div {
                    class: "font-medium text-foreground",
                    "Active source: {tag}"
                }
                p {
                    class: "mt-1 text-muted-foreground",
                    "Clicking another external trigger while open switches the payload in place without closing the drawer."
                }
            }
        }
        Drawer::Footer {
            Drawer::Close {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Close"
                        }
                    }
                }),
            }
        }
    }
}

#[component]
pub fn DrawerDetachedHandle() -> Element {
    let handle = use_drawer_handle::<AccountDetailPayload>();
    let handle_for_imperative = handle.clone();

    rsx! {
        div {
            class: "flex flex-wrap items-center gap-2",
            Drawer::Trigger {
                id: "drawer-detached-trigger-a",
                handle: handle.clone(),
                payload: Some(OverlayPayload::new(AccountDetailPayload {
                    title: "Billing Profile",
                    summary: "Manage payment methods, invoices, and tax identifiers.",
                    tag: "Trigger A",
                })),
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Billing Profile"
                        }
                    }
                }),
            }
            Drawer::Trigger {
                id: "drawer-detached-trigger-b",
                handle: handle.clone(),
                payload: Some(OverlayPayload::new(AccountDetailPayload {
                    title: "Security Keys",
                    summary: "Review hardware passkeys, active sessions, and recovery codes.",
                    tag: "Trigger B",
                })),
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Security Keys"
                        }
                    }
                }),
            }
            Button {
                id: "drawer-detached-imperative",
                variant: ButtonVariant::Secondary,
                on_click: move |_| {
                    handle_for_imperative.open_with_payload(AccountDetailPayload {
                        title: "Imperative Audit Log",
                        summary: "Opened directly via handle.open_with_payload() without attaching to a trigger.",
                        tag: "Imperative",
                    });
                },
                "Open Imperatively"
            }
            Drawer::Root {
                handle: handle.clone(),
                modal: false,
                disable_pointer_dismissal: true,
                swipe_direction: Some(DrawerSwipeDirection::Right),
                Drawer::Content {
                    id: "drawer-detached-popup",
                    DetachedDrawerBody {}
                }
            }
        }
    }
}
