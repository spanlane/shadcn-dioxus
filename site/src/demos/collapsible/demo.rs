use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronsUpDown;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Collapsible, CollapsibleContent, CollapsibleTrigger,
};

#[component]
pub fn CollapsibleDemo() -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        Collapsible {
            open: Some(open()),
            on_open_change: move |next| open.set(next),
            class: "flex w-[350px] flex-col gap-2",
            div { class: "flex items-center justify-between gap-4 px-4",
                h4 { class: "text-sm font-semibold", "Order #4189" }
                CollapsibleTrigger {
                    child: Callback::new(|attrs: Vec<Attribute>| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Icon,
                                class: "size-8",
                                attributes: attrs,
                                ChevronsUpDown { "aria-hidden": "true" }
                                span { class: "sr-only", "Toggle details" }
                            }
                        }
                    }),
                }
            }
            div { class: "flex items-center justify-between rounded-md border px-4 py-2 text-sm",
                span { class: "text-muted-foreground", "Status" }
                span { class: "font-medium", "Shipped" }
            }
            CollapsibleContent { class: "flex flex-col gap-2",
                div { class: "rounded-md border px-4 py-2 text-sm",
                    p { class: "font-medium", "Shipping address" }
                    p { class: "text-muted-foreground", "100 Market St, San Francisco" }
                }
                div { class: "rounded-md border px-4 py-2 text-sm",
                    p { class: "font-medium", "Items" }
                    p { class: "text-muted-foreground", "2x Studio Headphones" }
                }
            }
        }
    }
}
