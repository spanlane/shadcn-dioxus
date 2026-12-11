use dioxus::prelude::*;
use shadcn_dioxus::icons::{Minus, Plus};
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Direction, Drawer, DrawerClose, DrawerContent,
    DrawerDescription, DrawerDirection, DrawerFooter, DrawerHeader, DrawerTitle, DrawerTrigger,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct DrawerCopy {
    trigger: &'static str,
    title: &'static str,
    description: &'static str,
    calories_per_day: &'static str,
    decrease: &'static str,
    increase: &'static str,
    submit: &'static str,
    cancel: &'static str,
}

const TRANSLATIONS: Translations<DrawerCopy> = Translations {
    en: DrawerCopy {
        trigger: "Open Drawer",
        title: "Move Goal",
        description: "Set your daily activity goal.",
        calories_per_day: "Calories/day",
        decrease: "Decrease",
        increase: "Increase",
        submit: "Submit",
        cancel: "Cancel",
    },
    ar: DrawerCopy {
        trigger: "فتح الدرج",
        title: "نقل الهدف",
        description: "حدد هدف نشاطك اليومي.",
        calories_per_day: "سعرات حرارية/يوم",
        decrease: "تقليل",
        increase: "زيادة",
        submit: "إرسال",
        cancel: "إلغاء",
    },
    he: DrawerCopy {
        trigger: "פתח מגירה",
        title: "הזז מטרה",
        description: "הגדר את יעד הפעילות היומי שלך.",
        calories_per_day: "קלוריות/יום",
        decrease: "הקטן",
        increase: "הגדל",
        submit: "שלח",
        cancel: "בטל",
    },
};

#[component]
pub fn DrawerRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir();
    let dir_str = lang.dir_str();
    let data_lang = (dir == Direction::Rtl).then_some(lang.code());
    let mut goal = use_signal(|| 350i32);

    let trigger_label = t.trigger;
    let submit_label = t.submit;
    let cancel_label = t.cancel;

    rsx! {
        Drawer {
            direction: DrawerDirection::Bottom,
            dir: Some(dir),
            DrawerTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "{trigger_label}"
                        }
                    }
                }),
            }
            DrawerContent {
                "dir": dir_str,
                "data-lang": data_lang,
                div {
                    class: "mx-auto w-full max-w-sm",
                    DrawerHeader {
                        DrawerTitle { "{t.title}" }
                        DrawerDescription { "{t.description}" }
                    }
                    div {
                        class: "p-4 pb-0",
                        div {
                            class: "flex items-center justify-center gap-2",
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Icon,
                                class: "h-8 w-8 shrink-0 rounded-full",
                                disabled: goal() <= 200,
                                on_click: move |_| goal.set((goal() - 10).max(200)),
                                Minus {}
                                span { class: "sr-only", "{t.decrease}" }
                            }
                            div {
                                class: "flex-1 text-center",
                                div {
                                    class: "text-6xl font-bold tracking-tighter tabular-nums",
                                    "{goal}"
                                }
                                div {
                                    class: "text-[0.70rem] uppercase text-muted-foreground",
                                    "{t.calories_per_day}"
                                }
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Icon,
                                class: "h-8 w-8 shrink-0 rounded-full",
                                disabled: goal() >= 400,
                                on_click: move |_| goal.set((goal() + 10).min(400)),
                                Plus {}
                                span { class: "sr-only", "{t.increase}" }
                            }
                        }
                    }
                    DrawerFooter {
                        DrawerClose {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        attributes: attrs,
                                        "{submit_label}"
                                    }
                                }
                            }),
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
}
