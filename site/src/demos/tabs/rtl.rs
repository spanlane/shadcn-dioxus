use dioxus::prelude::*;
use shadcn_dioxus::{Card, Direction, Tabs, TabsDirection};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct TabsCopy {
    overview: &'static str,
    analytics: &'static str,
    reports: &'static str,
    settings: &'static str,
    overview_title: &'static str,
    overview_desc: &'static str,
    overview_content: &'static str,
    analytics_title: &'static str,
    analytics_desc: &'static str,
    analytics_content: &'static str,
    reports_title: &'static str,
    reports_desc: &'static str,
    reports_content: &'static str,
    settings_title: &'static str,
    settings_desc: &'static str,
    settings_content: &'static str,
}

const TRANSLATIONS: Translations<TabsCopy> = Translations {
    en: TabsCopy {
        overview: "Overview",
        analytics: "Analytics",
        reports: "Reports",
        settings: "Settings",
        overview_title: "Overview",
        overview_desc: "View your key metrics and recent project activity. Track progress across all your active projects.",
        overview_content: "You have 12 active projects and 3 pending tasks.",
        analytics_title: "Analytics",
        analytics_desc: "Track performance and user engagement metrics. Monitor trends and identify growth opportunities.",
        analytics_content: "Page views are up 25% compared to last month.",
        reports_title: "Reports",
        reports_desc: "Generate and download your detailed reports. Export data in multiple formats for analysis.",
        reports_content: "You have 5 reports ready and available to export.",
        settings_title: "Settings",
        settings_desc: "Manage your account preferences and options. Customize your experience to fit your needs.",
        settings_content: "Configure notifications, security, and themes.",
    },
    ar: TabsCopy {
        overview: "نظرة عامة",
        analytics: "التحليلات",
        reports: "التقارير",
        settings: "الإعدادات",
        overview_title: "نظرة عامة",
        overview_desc: "عرض مقاييسك الرئيسية وأنشطة المشروع الأخيرة. تتبع التقدم عبر جميع مشاريعك النشطة.",
        overview_content: "لديك ١٢ مشروعًا نشطًا و٣ مهام معلقة.",
        analytics_title: "التحليلات",
        analytics_desc: "تتبع مقاييس الأداء ومشاركة المستخدمين. راقب الاتجاهات وحدد فرص النمو.",
        analytics_content: "زادت مشاهدات الصفحة بنسبة ٢٥٪ مقارنة بالشهر الماضي.",
        reports_title: "التقارير",
        reports_desc: "إنشاء وتنزيل تقاريرك التفصيلية. تصدير البيانات بتنسيقات متعددة للتحليل.",
        reports_content: "لديك ٥ تقارير جاهزة ومتاحة للتصدير.",
        settings_title: "الإعدادات",
        settings_desc: "إدارة تفضيلات حسابك وخياراته. تخصيص تجربتك لتناسب احتياجاتك.",
        settings_content: "تكوين الإشعارات والأمان والسمات.",
    },
    he: TabsCopy {
        overview: "סקירה כללית",
        analytics: "אנליטיקה",
        reports: "דוחות",
        settings: "הגדרות",
        overview_title: "סקירה כללית",
        overview_desc: "הצג את המדדים העיקריים שלך ופעילות הפרויקט האחרונה. עקוב אחר התקדמות בכל הפרויקטים הפעילים שלך.",
        overview_content: "יש לך 12 פרויקטים פעילים ו-3 משימות ממתינות.",
        analytics_title: "אנליטיקה",
        analytics_desc: "עקוב אחר ביצועים ומדדי מעורבות משתמשים. עקוב אחר מגמות וזהה הזדמנויות צמיחה.",
        analytics_content: "צפיות בדף עלו ב-25% בהשוואה לחודש שעבר.",
        reports_title: "דוחות",
        reports_desc: "צור והורד את הדוחות המפורטים שלך. ייצא נתונים בפורמטים מרובים לניתוח.",
        reports_content: "יש לך 5 דוחות מוכנים וזמינים לייצוא.",
        settings_title: "הגדרות",
        settings_desc: "נהל את העדפות החשבון והאפשרויות שלך. התאם אישית את החוויה שלך כך שתתאים לצרכים שלך.",
        settings_content: "הגדר התראות, אבטחה וערכות נושא.",
    },
};

#[component]
pub fn TabsRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();
    let tabs_dir = if lang.dir() == Direction::Rtl {
        TabsDirection::Rtl
    } else {
        TabsDirection::Ltr
    };

    rsx! {
        Tabs::Root {
            default_value: "overview",
            dir: Some(tabs_dir),
            class: "w-full max-w-sm",
            Tabs::List {
                "dir": dir_str,
                Tabs::Trigger { value: "overview", "{t.overview}" }
                Tabs::Trigger { value: "analytics", "{t.analytics}" }
                Tabs::Trigger { value: "reports", "{t.reports}" }
                Tabs::Trigger { value: "settings", "{t.settings}" }
            }
            Tabs::Content {
                value: "overview",
                Card::Root {
                    "dir": dir_str,
                    Card::Header {
                        Card::Title { "{t.overview_title}" }
                        Card::Description { "{t.overview_desc}" }
                    }
                    Card::Content {
                        class: "text-sm text-muted-foreground",
                        "{t.overview_content}"
                    }
                }
            }
            Tabs::Content {
                value: "analytics",
                Card::Root {
                    "dir": dir_str,
                    Card::Header {
                        Card::Title { "{t.analytics_title}" }
                        Card::Description { "{t.analytics_desc}" }
                    }
                    Card::Content {
                        class: "text-sm text-muted-foreground",
                        "{t.analytics_content}"
                    }
                }
            }
            Tabs::Content {
                value: "reports",
                Card::Root {
                    "dir": dir_str,
                    Card::Header {
                        Card::Title { "{t.reports_title}" }
                        Card::Description { "{t.reports_desc}" }
                    }
                    Card::Content {
                        class: "text-sm text-muted-foreground",
                        "{t.reports_content}"
                    }
                }
            }
            Tabs::Content {
                value: "settings",
                Card::Root {
                    "dir": dir_str,
                    Card::Header {
                        Card::Title { "{t.settings_title}" }
                        Card::Description { "{t.settings_desc}" }
                    }
                    Card::Content {
                        class: "text-sm text-muted-foreground",
                        "{t.settings_content}"
                    }
                }
            }
        }
    }
}
