use dioxus::prelude::*;
use dioxus_icons::lucide::ArrowRight;
use shadcn_dioxus::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, CardContent, CardDescription,
    CardFooter, CardHeader, CardTitle, Direction, DirectionProvider, use_direction,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum DemoLocale {
    En,
    Ar,
    He,
}

impl DemoLocale {
    const fn dir(self) -> Direction {
        match self {
            Self::En => Direction::Ltr,
            Self::Ar | Self::He => Direction::Rtl,
        }
    }

    const fn dir_str(self) -> &'static str {
        match self {
            Self::En => "ltr",
            Self::Ar | Self::He => "rtl",
        }
    }

    const fn lang_code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ar => "ar",
            Self::He => "he",
        }
    }
}

#[component]
fn DirectionalCard(locale: DemoLocale) -> Element {
    let active_dir = use_direction(None);
    let badge_label = match active_dir {
        Direction::Ltr => "LTR",
        Direction::Rtl => "RTL",
    };

    let (title, description, body, action) = match locale {
        DemoLocale::En => (
            "Workspace Settings",
            "Inline alignment, borders, and directional icons adapt automatically.",
            "DirectionProvider shares reading direction with all descendant primitives while HTML dir activates logical CSS utilities.",
            "Continue",
        ),
        DemoLocale::Ar => (
            "إعدادات مساحة العمل",
            "تتكيف المحاذاة والحدود والأيقونات الاتجاهية تلقائياً.",
            "يوفر DirectionProvider اتجاه القراءة لجميع المكونات الفرعية بينما يفعل dir خصائص CSS المنطقية.",
            "متابعة",
        ),
        DemoLocale::He => (
            "הגדרות סביבת עבודה",
            "יישור, גבולות וסמלים כיווניים מותאמים באופן אוטומטי.",
            "DirectionProvider משתף את כיוון הקריאה עם כל הרכיבים הפנימיים בעוד dir מפעיל כללי CSS לוגיים.",
            "המשך",
        ),
    };

    rsx! {
        Card {
            class: "w-full",
            CardHeader {
                div {
                    class: "flex items-center justify-between gap-2",
                    CardTitle { "{title}" }
                    Badge {
                        variant: BadgeVariant::Secondary,
                        "use_direction() = {badge_label}"
                    }
                }
                CardDescription { "{description}" }
            }
            CardContent {
                p {
                    class: "border-s-2 border-primary ps-3 text-sm text-muted-foreground",
                    "{body}"
                }
            }
            CardFooter {
                Button {
                    size: ButtonSize::Sm,
                    class: "ms-auto",
                    "{action}"
                    ArrowRight { class: "cn-rtl-flip ms-1.5 size-4", "aria-hidden": "true" }
                }
            }
        }
    }
}

#[component]
pub fn DirectionDemo() -> Element {
    let mut locale = use_signal(|| DemoLocale::Ar);
    let current = locale();
    let dir = current.dir();
    let dir_str = current.dir_str();
    let data_lang = (dir == Direction::Rtl).then_some(current.lang_code());

    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-4",
            div {
                class: "flex flex-wrap items-center gap-2",
                for (opt, label) in [
                    (DemoLocale::En, "English (LTR)"),
                    (DemoLocale::Ar, "العربية (RTL)"),
                    (DemoLocale::He, "עברית (RTL)"),
                ] {
                    Button {
                        key: "{label}",
                        variant: if current == opt {
                            ButtonVariant::Default
                        } else {
                            ButtonVariant::Outline
                        },
                        size: ButtonSize::Sm,
                        on_click: move |_| locale.set(opt),
                        "{label}"
                    }
                }
            }
            div {
                dir: dir_str,
                lang: current.lang_code(),
                "data-lang": data_lang,
                DirectionProvider {
                    dir: Some(dir),
                    DirectionalCard { locale: current }
                }
            }
        }
    }
}
