use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowUpRight, FolderCode};
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Empty, EmptyContent, EmptyDescription, EmptyHeader,
    EmptyMedia, EmptyMediaVariant, EmptyTitle,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    title: &'static str,
    description: &'static str,
    create_project: &'static str,
    import_project: &'static str,
    learn_more: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        title: "No Projects Yet",
        description: "You haven't created any projects yet. Get started by creating your first project.",
        create_project: "Create Project",
        import_project: "Import Project",
        learn_more: "Learn More",
    },
    ar: Strings {
        title: "لا توجد مشاريع بعد",
        description: "لم تقم بإنشاء أي مشاريع بعد. ابدأ بإنشاء مشروعك الأول.",
        create_project: "إنشاء مشروع",
        import_project: "استيراد مشروع",
        learn_more: "تعرف على المزيد",
    },
    he: Strings {
        title: "אין פרויקטים עדיין",
        description: "עדיין לא יצרת פרויקטים. התחל על ידי יצירת הפרויקט הראשון שלך.",
        create_project: "צור פרויקט",
        import_project: "ייבא פרויקט",
        learn_more: "למד עוד",
    },
};

#[component]
pub fn EmptyRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);

    rsx! {
        Empty {
            dir: lang.dir_str(),
            EmptyHeader {
                EmptyMedia {
                    variant: EmptyMediaVariant::Icon,
                    FolderCode { "aria-hidden": "true" }
                }
                EmptyTitle { "{t.title}" }
                EmptyDescription { "{t.description}" }
            }
            EmptyContent {
                class: "flex-row justify-center gap-2",
                Button { "{t.create_project}" }
                Button { variant: ButtonVariant::Outline, "{t.import_project}" }
            }
            Button {
                variant: ButtonVariant::Link,
                size: ButtonSize::Sm,
                class: "text-muted-foreground",
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        a {
                            href: "#",
                            ..attrs,
                            "{t.learn_more}"
                            ArrowUpRight {
                                class: "size-4 rtl:rotate-270",
                                "data-icon": "inline-end",
                                "aria-hidden": "true",
                            }
                        }
                    }
                }),
            }
        }
    }
}
