use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronsUpDown;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Collapsible, CollapsibleContent, CollapsibleTrigger,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct CollapsibleCopy {
    order_number: &'static str,
    toggle_label: &'static str,
    status: &'static str,
    shipped: &'static str,
    shipping_address: &'static str,
    address: &'static str,
    items: &'static str,
    items_desc: &'static str,
}

const TRANSLATIONS: Translations<CollapsibleCopy> = Translations {
    en: CollapsibleCopy {
        order_number: "Order #4189",
        toggle_label: "Toggle details",
        status: "Status",
        shipped: "Shipped",
        shipping_address: "Shipping address",
        address: "100 Market St, San Francisco",
        items: "Items",
        items_desc: "2x Studio Headphones",
    },
    ar: CollapsibleCopy {
        order_number: "الطلب #4189",
        toggle_label: "تبديل التفاصيل",
        status: "الحالة",
        shipped: "تم الشحن",
        shipping_address: "عنوان الشحن",
        address: "100 Market St, San Francisco",
        items: "العناصر",
        items_desc: "2x سماعات الاستوديو",
    },
    he: CollapsibleCopy {
        order_number: "הזמנה #4189",
        toggle_label: "הצג או הסתר פרטים",
        status: "סטטוס",
        shipped: "נשלח",
        shipping_address: "כתובת משלוח",
        address: "100 Market St, San Francisco",
        items: "פריטים",
        items_desc: "2x אוזניות סטודיו",
    },
};

#[component]
pub fn CollapsibleRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let mut open = use_signal(|| false);

    rsx! {
        Collapsible {
            open: Some(open()),
            on_open_change: move |next| open.set(next),
            class: "flex w-[350px] flex-col gap-2",
            "dir": lang.dir_str(),
            div { class: "flex items-center justify-between gap-4 px-4",
                h4 { class: "text-sm font-semibold", "{t.order_number}" }
                CollapsibleTrigger {
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Icon,
                                class: "size-8",
                                attributes: attrs,
                                ChevronsUpDown { "aria-hidden": "true" }
                                span { class: "sr-only", "{t.toggle_label}" }
                            }
                        }
                    }),
                }
            }
            div { class: "flex items-center justify-between rounded-md border px-4 py-2 text-sm",
                span { class: "text-muted-foreground", "{t.status}" }
                span { class: "font-medium", "{t.shipped}" }
            }
            CollapsibleContent { class: "flex flex-col gap-2",
                div { class: "rounded-md border px-4 py-2 text-sm",
                    p { class: "font-medium", "{t.shipping_address}" }
                    p { class: "text-muted-foreground", "{t.address}" }
                }
                div { class: "rounded-md border px-4 py-2 text-sm",
                    p { class: "font-medium", "{t.items}" }
                    p { class: "text-muted-foreground", "{t.items_desc}" }
                }
            }
        }
    }
}
