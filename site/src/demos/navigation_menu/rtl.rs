use dioxus::prelude::*;
use dioxus_icons::lucide::{CircleAlert, CircleCheck, CircleDashed};
use shadcn_dioxus::{
    Direction, NavigationMenu, NavigationMenuAlign, navigation_menu_trigger_style,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    getting_started: &'static str,
    introduction: &'static str,
    introduction_desc: &'static str,
    installation: &'static str,
    installation_desc: &'static str,
    typography: &'static str,
    typography_desc: &'static str,
    components: &'static str,
    alert_dialog: &'static str,
    alert_dialog_desc: &'static str,
    hover_card: &'static str,
    hover_card_desc: &'static str,
    progress: &'static str,
    progress_desc: &'static str,
    scroll_area: &'static str,
    scroll_area_desc: &'static str,
    tabs: &'static str,
    tabs_desc: &'static str,
    tooltip: &'static str,
    tooltip_desc: &'static str,
    with_icon: &'static str,
    backlog: &'static str,
    to_do: &'static str,
    done: &'static str,
    docs: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        getting_started: "Getting started",
        introduction: "Introduction",
        introduction_desc: "Re-usable components built with Tailwind CSS.",
        installation: "Installation",
        installation_desc: "How to install dependencies and structure your app.",
        typography: "Typography",
        typography_desc: "Styles for headings, paragraphs, lists...etc",
        components: "Components",
        alert_dialog: "Alert Dialog",
        alert_dialog_desc: "A modal dialog that interrupts the user with important content and expects a response.",
        hover_card: "Hover Card",
        hover_card_desc: "For sighted users to preview content available behind a link.",
        progress: "Progress",
        progress_desc: "Displays an indicator showing the completion progress of a task, typically displayed as a progress bar.",
        scroll_area: "Scroll-area",
        scroll_area_desc: "Visually or semantically separates content.",
        tabs: "Tabs",
        tabs_desc: "A set of layered sections of content—known as tab panels—that are displayed one at a time.",
        tooltip: "Tooltip",
        tooltip_desc: "A popup that displays information related to an element when the element receives keyboard focus or the mouse hovers over it.",
        with_icon: "With Icon",
        backlog: "Backlog",
        to_do: "To Do",
        done: "Done",
        docs: "Docs",
    },
    ar: Strings {
        getting_started: "البدء",
        introduction: "مقدمة",
        introduction_desc: "مكونات قابلة لإعادة الاستخدام مبنية باستخدام Tailwind CSS.",
        installation: "التثبيت",
        installation_desc: "كيفية تثبيت التبعيات وتنظيم تطبيقك.",
        typography: "الطباعة",
        typography_desc: "أنماط للعناوين والفقرات والقوائم...إلخ",
        components: "المكونات",
        alert_dialog: "حوار التنبيه",
        alert_dialog_desc: "حوار نافذة يقطع المستخدم بمحتوى مهم ويتوقع استجابة.",
        hover_card: "بطاقة التحويم",
        hover_card_desc: "للمستخدمين المبصرين لمعاينة المحتوى المتاح خلف الرابط.",
        progress: "التقدم",
        progress_desc: "يعرض مؤشرًا يوضح تقدم إتمام المهمة، عادةً يتم عرضه كشريط تقدم.",
        scroll_area: "منطقة التمرير",
        scroll_area_desc: "يفصل المحتوى بصريًا أو دلاليًا.",
        tabs: "التبويبات",
        tabs_desc: "مجموعة من أقسام المحتوى المتعددة الطبقات—المعروفة بألواح التبويب—التي يتم عرضها واحدة في كل مرة.",
        tooltip: "تلميح",
        tooltip_desc: "نافذة منبثقة تعرض معلومات متعلقة بعنصر عندما يتلقى العنصر التركيز على لوحة المفاتيح أو عند تحويم الماوس فوقه.",
        with_icon: "مع أيقونة",
        backlog: "قائمة الانتظار",
        to_do: "المهام",
        done: "منجز",
        docs: "الوثائق",
    },
    he: Strings {
        getting_started: "התחלה",
        introduction: "הקדמה",
        introduction_desc: "רכיבים לשימוש חוזר שנבנו עם Tailwind CSS.",
        installation: "התקנה",
        installation_desc: "כיצד להתקין תלויות ולבנות את האפליקציה שלך.",
        typography: "טיפוגרפיה",
        typography_desc: "סגנונות לכותרות, פסקאות, רשימות...וכו'",
        components: "רכיבים",
        alert_dialog: "דיאלוג התראה",
        alert_dialog_desc: "דיאלוג מודאלי שמפריע למשתמש עם תוכן חשוב ומצפה לתגובה.",
        hover_card: "כרטיס ריחוף",
        hover_card_desc: "למשתמשים רואים כדי להציג תצוגה מקדימה של תוכן זמין מאחורי קישור.",
        progress: "התקדמות",
        progress_desc: "מציג אינדיקטור המציג את התקדמות ההשלמה של משימה, בדרך כלל מוצג כסרגל התקדמות.",
        scroll_area: "אזור גלילה",
        scroll_area_desc: "מפריד תוכן חזותית או סמנטית.",
        tabs: "כרטיסיות",
        tabs_desc: "קבוצה של חלקי תוכן מרובדים—המכונים לוחות כרטיסיות—המוצגים אחד בכל פעם.",
        tooltip: "טולטיפ",
        tooltip_desc: "חלון קופץ המציג מידע הקשור לאלמנט כאשר האלמנט מקבל מיקוד מקלדת או כאשר העכבר מרחף מעליו.",
        with_icon: "עם אייקון",
        backlog: "רשימת המתנה",
        to_do: "לעשות",
        done: "הושלם",
        docs: "תיעוד",
    },
};

#[component]
fn RtlNavListItem(title: &'static str, href: &'static str, description: &'static str) -> Element {
    rsx! {
        li {
            NavigationMenu::Link { href: href,
                div { class: "flex flex-col gap-1 text-sm",
                    div { class: "leading-none font-medium", "{title}" }
                    div { class: "line-clamp-2 text-muted-foreground", "{description}" }
                }
            }
        }
    }
}

#[component]
pub fn NavigationMenuRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir();
    let dir_str = lang.dir_str();
    let data_lang = (dir == Direction::Rtl).then_some(lang.code());

    let items = [
        (
            "alert-dialog",
            t.alert_dialog,
            "/docs/components/alert-dialog",
            t.alert_dialog_desc,
        ),
        (
            "hover-card",
            t.hover_card,
            "/docs/components/hover-card",
            t.hover_card_desc,
        ),
        (
            "progress",
            t.progress,
            "/docs/components/progress",
            t.progress_desc,
        ),
        (
            "scroll-area",
            t.scroll_area,
            "/docs/components/scroll-area",
            t.scroll_area_desc,
        ),
        ("tabs", t.tabs, "/docs/components/tabs", t.tabs_desc),
        (
            "tooltip",
            t.tooltip,
            "/docs/components/tooltip",
            t.tooltip_desc,
        ),
    ];

    let align = if dir == Direction::Rtl {
        NavigationMenuAlign::End
    } else {
        NavigationMenuAlign::Start
    };

    rsx! {
        NavigationMenu::Root { dir: Some(dir), align: align,
            NavigationMenu::List {
                NavigationMenu::Item { value: "getting-started",
                    NavigationMenu::Trigger { "{t.getting_started}" }
                    NavigationMenu::Content { "dir": dir_str, "data-lang": data_lang,
                        ul { class: "w-96",
                            RtlNavListItem {
                                href: "/docs",
                                title: t.introduction,
                                description: t.introduction_desc,
                            }
                            RtlNavListItem {
                                href: "/docs/installation",
                                title: t.installation,
                                description: t.installation_desc,
                            }
                            RtlNavListItem {
                                href: "/docs/components/typography",
                                title: t.typography,
                                description: t.typography_desc,
                            }
                        }
                    }
                }
                NavigationMenu::Item { value: "components", class: "hidden md:flex",
                    NavigationMenu::Trigger { "{t.components}" }
                    NavigationMenu::Content { "dir": dir_str, "data-lang": data_lang,
                        ul { class: "grid w-[400px] gap-2 md:w-[500px] md:grid-cols-2 lg:w-[600px]",
                            for (key, title, href, desc) in items {
                                RtlNavListItem {
                                    key: "{key}",
                                    title: title,
                                    href: href,
                                    description: desc,
                                }
                            }
                        }
                    }
                }
                NavigationMenu::Item { value: "with-icon",
                    NavigationMenu::Trigger { "{t.with_icon}" }
                    NavigationMenu::Content { "dir": dir_str, "data-lang": data_lang,
                        ul { class: "grid w-[200px]",
                            li {
                                NavigationMenu::Link {
                                    href: "#",
                                    class: "flex-row items-center gap-2",
                                    CircleAlert { "aria-hidden": "true" }
                                    "{t.backlog}"
                                }
                                NavigationMenu::Link {
                                    href: "#",
                                    class: "flex-row items-center gap-2",
                                    CircleDashed { "aria-hidden": "true" }
                                    "{t.to_do}"
                                }
                                NavigationMenu::Link {
                                    href: "#",
                                    class: "flex-row items-center gap-2",
                                    CircleCheck { "aria-hidden": "true" }
                                    "{t.done}"
                                }
                            }
                        }
                    }
                }
                NavigationMenu::Item { value: "docs",
                    NavigationMenu::Link {
                        href: "/docs",
                        class: navigation_menu_trigger_style(),
                        "data-lang": data_lang,
                        "{t.docs}"
                    }
                }
            }
        }
    }
}
