use dioxus::prelude::*;
use shadcn_dioxus::sonner::{ToastOptions, toast};
use shadcn_dioxus::{
    Badge, BadgeVariant, Button, ButtonVariant, Direction, Drawer, DrawerClose, DrawerContent,
    DrawerDescription, DrawerFooter, DrawerHeader, DrawerSwipeDirection, DrawerTitle,
    DrawerTrigger, Field, FieldContent, FieldDescription, FieldLabel, FieldOrientation, FieldTitle,
    RadioGroup, RadioGroupItem, use_is_mobile,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct DrawerCopy {
    trigger: &'static str,
    title: &'static str,
    description: &'static str,
    confirm: &'static str,
    cancel: &'static str,
    toast_title: &'static str,
    asap_label: &'static str,
    asap_description: &'static str,
    asap_badge: &'static str,
    slot_500_label: &'static str,
    slot_500_description: &'static str,
    slot_530_label: &'static str,
    slot_530_description: &'static str,
    slot_600_label: &'static str,
    slot_600_description: &'static str,
    slot_630_label: &'static str,
    slot_630_description: &'static str,
}

const TRANSLATIONS: Translations<DrawerCopy> = Translations {
    en: DrawerCopy {
        trigger: "Open Drawer",
        title: "Pick a delivery time",
        description: "We'll prepare your order as soon as possible.",
        confirm: "Confirm Delivery Time",
        cancel: "Cancel",
        toast_title: "Delivery time confirmed",
        asap_label: "Standard delivery",
        asap_description: "25–35 min · Driver assigned now",
        asap_badge: "Fastest",
        slot_500_label: "5:00 PM – 5:15 PM",
        slot_500_description: "Prep starts at 4:45 PM",
        slot_530_label: "5:30 PM – 5:45 PM",
        slot_530_description: "Good if you're heading home",
        slot_600_label: "6:00 PM – 6:15 PM",
        slot_600_description: "Most popular · High demand",
        slot_630_label: "6:30 PM – 6:45 PM",
        slot_630_description: "Last slot before kitchen closes",
    },
    ar: DrawerCopy {
        trigger: "فتح الدرج",
        title: "اختر وقت التوصيل",
        description: "سنجهز طلبك في أقرب وقت ممكن.",
        confirm: "تأكيد وقت التوصيل",
        cancel: "إلغاء",
        toast_title: "تم تأكيد وقت التوصيل",
        asap_label: "توصيل قياسي",
        asap_description: "25–35 دقيقة · تم تعيين السائق الآن",
        asap_badge: "الأسرع",
        slot_500_label: "5:00 م – 5:15 م",
        slot_500_description: "يبدأ التحضير في 4:45 م",
        slot_530_label: "5:30 م – 5:45 م",
        slot_530_description: "مناسب إذا كنت في الطريق إلى المنزل",
        slot_600_label: "6:00 م – 6:15 م",
        slot_600_description: "الأكثر شيوعًا · طلب مرتفع",
        slot_630_label: "6:30 م – 6:45 م",
        slot_630_description: "آخر موعد قبل إغلاق المطبخ",
    },
    he: DrawerCopy {
        trigger: "פתח מגירה",
        title: "בחר זמן משלוח",
        description: "נכין את ההזמנה שלך בהקדם האפשרי.",
        confirm: "אשר זמן משלוח",
        cancel: "בטל",
        toast_title: "זמן המשלוח אושר",
        asap_label: "משלוח רגיל",
        asap_description: "25–35 דק׳ · נהג הוקצה כעת",
        asap_badge: "הכי מהיר",
        slot_500_label: "17:00 – 17:15",
        slot_500_description: "ההכנה מתחילה ב-16:45",
        slot_530_label: "17:30 – 17:45",
        slot_530_description: "מתאים אם אתה בדרך הביתה",
        slot_600_label: "18:00 – 18:15",
        slot_600_description: "הפופולרי ביותר · ביקוש גבוה",
        slot_630_label: "18:30 – 18:45",
        slot_630_description: "המשבצת האחרונה לפני סגירת המטבח",
    },
};

#[component]
pub fn DrawerRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir();
    let dir_str = lang.dir_str();
    let data_lang = (dir == Direction::Rtl).then_some(lang.code());
    let mut open = use_signal(|| false);
    let mut delivery_time = use_signal(|| "asap".to_string());
    let is_mobile = use_is_mobile();

    let swipe_direction = if is_mobile() {
        DrawerSwipeDirection::Down
    } else {
        DrawerSwipeDirection::Right
    };

    let trigger_label = t.trigger;
    let confirm_label = t.confirm;
    let cancel_label = t.cancel;
    let toast_title = t.toast_title;

    let slots = [
        (
            "asap",
            "delivery-asap-rtl",
            t.asap_label,
            t.asap_description,
            Some(t.asap_badge),
        ),
        (
            "5-00",
            "delivery-5-00-rtl",
            t.slot_500_label,
            t.slot_500_description,
            None,
        ),
        (
            "5-30",
            "delivery-5-30-rtl",
            t.slot_530_label,
            t.slot_530_description,
            None,
        ),
        (
            "6-00",
            "delivery-6-00-rtl",
            t.slot_600_label,
            t.slot_600_description,
            None,
        ),
        (
            "6-30",
            "delivery-6-30-rtl",
            t.slot_630_label,
            t.slot_630_description,
            None,
        ),
    ];

    rsx! {
        Drawer {
            open: Some(open()),
            on_open_change: move |next: bool| open.set(next),
            show_swipe_handle: is_mobile(),
            swipe_direction: Some(swipe_direction),
            dir: Some(dir),
            DrawerTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Secondary,
                            attributes: attrs,
                            "{trigger_label}"
                        }
                    }
                }),
            }
            DrawerContent {
                "dir": dir_str,
                "data-lang": data_lang,
                DrawerHeader {
                    DrawerTitle { "{t.title}" }
                    DrawerDescription { "{t.description}" }
                }
                div {
                    class: "flex-1 overflow-y-auto p-4",
                    RadioGroup {
                        value: delivery_time(),
                        on_value_change: move |next: String| delivery_time.set(next),
                        class: "gap-2",
                        dir: Some(dir),
                        for (value, id, label, desc, badge) in slots {
                            FieldLabel {
                                key: "{value}",
                                r#for: id,
                                has_field: true,
                                "dir": dir_str,
                                Field {
                                    orientation: FieldOrientation::Horizontal,
                                    has_content: true,
                                    FieldContent {
                                        FieldTitle {
                                            class: "flex items-center gap-2",
                                            "{label}"
                                            if let Some(badge_text) = badge {
                                                Badge {
                                                    variant: BadgeVariant::Secondary,
                                                    "{badge_text}"
                                                }
                                            }
                                        }
                                        FieldDescription {
                                            "dir": dir_str,
                                            "{desc}"
                                        }
                                    }
                                    RadioGroupItem {
                                        value: value,
                                        id: id,
                                        "dir": dir_str,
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
                            if let Some((_, _, label, _, _)) =
                                slots.iter().find(|(v, _, _, _, _)| *v == current)
                            {
                                open.set(false);
                                let _ = toast::message(
                                    toast_title,
                                    Some(ToastOptions {
                                        description: Some((*label).to_string()),
                                        ..Default::default()
                                    }),
                                );
                            }
                        },
                        "{confirm_label}"
                    }
                    DrawerClose {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    attributes: attrs,
                                    "{cancel_label}"
                                }
                            }
                        }),
                    }
                }
            }
        }
    }
}
