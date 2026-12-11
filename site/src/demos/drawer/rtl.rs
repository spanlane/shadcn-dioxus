use dioxus::prelude::*;
use shadcn_dioxus::icons::{Minus, Plus};
use shadcn_dioxus::{
    BarChart, Button, ButtonSize, ButtonVariant, ChartConfig, ChartContainer, ChartDatum,
    Direction, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerDirection,
    DrawerFooter, DrawerHeader, DrawerTitle, DrawerTrigger,
};

const GOAL_DATA: &[f64] = &[
    400.0, 300.0, 200.0, 300.0, 200.0, 278.0, 189.0, 239.0, 300.0, 200.0, 278.0, 189.0, 349.0,
];

fn format_localized_int(value: i32, lang: Language) -> String {
    let raw = value.to_string();
    match lang {
        Language::Ar => raw
            .chars()
            .map(|ch| match ch {
                '0'..='9' => char::from_u32(0x0660 + (ch as u32 - '0' as u32)).unwrap_or(ch),
                other => other,
            })
            .collect(),
        Language::En | Language::He => raw,
    }
}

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
    let formatted_goal = format_localized_int(goal(), lang);

    let chart_config = ChartConfig::new().with_series("goal", "Goal", "var(--chart-2)");
    let mut chart_data: Vec<ChartDatum> = GOAL_DATA
        .iter()
        .copied()
        .map(|value| {
            ChartDatum::new(format_localized_int(value as i32, lang)).with_value("goal", value)
        })
        .collect();
    if dir == Direction::Rtl {
        chart_data.reverse();
    }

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
                            class: "flex items-center justify-center space-x-2",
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
                                    class: "text-7xl font-bold tracking-tighter",
                                    "{formatted_goal}"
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
                        div {
                            class: "mt-3 h-[120px]",
                            ChartContainer {
                                id: "drawer-goal-rtl",
                                config: chart_config,
                                data: chart_data.clone(),
                                class: "aspect-auto h-full w-full",
                                BarChart {
                                    data: chart_data,
                                    bar_radius: 0.0,
                                    show_grid: false,
                                    show_x_axis: true,
                                    show_y_axis: false,
                                }
                            }
                        }
                    }
                    DrawerFooter {
                        Button { "{submit_label}" }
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
