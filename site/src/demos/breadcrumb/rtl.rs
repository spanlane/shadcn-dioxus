use dioxus::prelude::*;
use dioxus_icons::lucide::Dot;
use shadcn_dioxus::icons::ChevronDown;
use shadcn_dioxus::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator, Direction, DropdownMenu, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuItem, DropdownMenuTrigger,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct BreadcrumbCopy {
    home: &'static str,
    components: &'static str,
    documentation: &'static str,
    themes: &'static str,
    github: &'static str,
    breadcrumb: &'static str,
}

const TRANSLATIONS: Translations<BreadcrumbCopy> = Translations {
    en: BreadcrumbCopy {
        home: "Home",
        components: "Components",
        documentation: "Documentation",
        themes: "Themes",
        github: "GitHub",
        breadcrumb: "Breadcrumb",
    },
    ar: BreadcrumbCopy {
        home: "الرئيسية",
        components: "المكونات",
        documentation: "التوثيق",
        themes: "السمات",
        github: "جيت هاب",
        breadcrumb: "مسار التنقل",
    },
    he: BreadcrumbCopy {
        home: "בית",
        components: "רכיבים",
        documentation: "תיעוד",
        themes: "ערכות נושא",
        github: "גיטהאב",
        breadcrumb: "פירורי לחם",
    },
};

#[component]
pub fn BreadcrumbRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let copy = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();
    let data_lang = (lang.dir() == Direction::Rtl).then_some(lang.code());
    let components_label = copy.components;

    rsx! {
        Breadcrumb { dir: "{dir_str}",
            BreadcrumbList {
                BreadcrumbItem {
                    BreadcrumbLink { href: "#home", "{copy.home}" }
                }
                BreadcrumbSeparator {
                    Dot { class: "size-4", "aria-hidden": "true" }
                }
                BreadcrumbItem {
                    DropdownMenu { dir: Some(lang.dir()),
                        DropdownMenuTrigger { class: "flex items-center gap-1",
                            "{components_label}"
                            ChevronDown { class: "size-3.5" }
                        }
                        DropdownMenuContent { "data-lang": data_lang,
                            DropdownMenuGroup {
                                DropdownMenuItem { "{copy.documentation}" }
                                DropdownMenuItem { "{copy.themes}" }
                                DropdownMenuItem { "{copy.github}" }
                            }
                        }
                    }
                }
                BreadcrumbSeparator {
                    Dot { class: "size-4", "aria-hidden": "true" }
                }
                BreadcrumbItem {
                    BreadcrumbPage { "{copy.breadcrumb}" }
                }
            }
        }
    }
}
