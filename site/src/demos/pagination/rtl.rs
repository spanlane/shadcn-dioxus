use dioxus::prelude::*;
use shadcn_dioxus::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink,
    PaginationNext, PaginationPrevious,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    previous: &'static str,
    next: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        previous: "Previous",
        next: "Next",
    },
    ar: Strings {
        previous: "السابق",
        next: "التالي",
    },
    he: Strings {
        previous: "הקודם",
        next: "הבא",
    },
};

fn format_page_num(num: usize, lang: Language) -> String {
    if lang == Language::Ar {
        const DIGITS: [char; 10] = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'];
        num.to_string()
            .chars()
            .map(|c| {
                c.to_digit(10)
                    .map_or(c, |d| DIGITS[d as usize])
            })
            .collect()
    } else {
        num.to_string()
    }
}

#[component]
pub fn PaginationRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir_str();
    let mut current = use_signal(|| 2usize);
    let page = current();

    rsx! {
        Pagination { "dir": dir,
            PaginationContent {
                PaginationItem {
                    PaginationPrevious {
                        href: "#rtl-prev",
                        text: t.previous,
                        on_click: move |evt: MouseEvent| {
                            evt.prevent_default();
                            current.set(current().saturating_sub(1).max(1));
                        },
                    }
                }
                for n in 1..=3usize {
                    PaginationItem { key: "{n}",
                        PaginationLink {
                            href: "#rtl-{n}",
                            is_active: page == n,
                            on_click: move |evt: MouseEvent| {
                                evt.prevent_default();
                                current.set(n);
                            },
                            "{format_page_num(n, lang)}"
                        }
                    }
                }
                PaginationItem {
                    PaginationEllipsis {}
                }
                PaginationItem {
                    PaginationNext {
                        href: "#rtl-next",
                        text: t.next,
                        on_click: move |evt: MouseEvent| {
                            evt.prevent_default();
                            current.set((current() + 1).min(3));
                        },
                    }
                }
            }
        }
    }
}
