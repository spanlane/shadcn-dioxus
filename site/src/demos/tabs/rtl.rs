use dioxus::prelude::*;
use shadcn_dioxus::{
    Card, CardContent, CardDescription, CardHeader, CardTitle, Direction, Tabs, TabsContent,
    TabsDirection, TabsList, TabsTrigger,
};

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
        Tabs {
            default_value: "overview",
            dir: Some(tabs_dir),
            class: "w-full max-w-sm",
            TabsList {
                "dir": dir_str,
                TabsTrigger { value: "overview", "{t.overview}" }
                TabsTrigger { value: "analytics", "{t.analytics}" }
                TabsTrigger { value: "reports", "{t.reports}" }
                TabsTrigger { value: "settings", "{t.settings}" }
            }
            TabsContent {
                value: "overview",
                Card {
                    "dir": dir_str,
                    CardHeader {
                        CardTitle { "{t.overview_title}" }
                        CardDescription { "{t.overview_desc}" }
                    }
                    CardContent {
                        class: "text-sm text-muted-foreground",
                        "{t.overview_content}"
                    }
                }
            }
            TabsContent {
                value: "analytics",
                Card {
                    "dir": dir_str,
                    CardHeader {
                        CardTitle { "{t.analytics_title}" }
                        CardDescription { "{t.analytics_desc}" }
                    }
                    CardContent {
                        class: "text-sm text-muted-foreground",
                        "{t.analytics_content}"
                    }
                }
            }
            TabsContent {
                value: "reports",
                Card {
                    "dir": dir_str,
                    CardHeader {
                        CardTitle { "{t.reports_title}" }
                        CardDescription { "{t.reports_desc}" }
                    }
                    CardContent {
                        class: "text-sm text-muted-foreground",
                        "{t.reports_content}"
                    }
                }
            }
            TabsContent {
                value: "settings",
                Card {
                    "dir": dir_str,
                    CardHeader {
                        CardTitle { "{t.settings_title}" }
                        CardDescription { "{t.settings_desc}" }
                    }
                    CardContent {
                        class: "text-sm text-muted-foreground",
                        "{t.settings_content}"
                    }
                }
            }
        }
    }
}
