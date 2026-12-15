use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowLeft, ArrowRight, RotateCw};
use shadcn_dioxus::{CheckedState, ContextMenu, ContextMenuItemVariant, Direction};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct ContextMenuCopy {
    right_click: &'static str,
    long_press: &'static str,
    navigation: &'static str,
    back: &'static str,
    forward: &'static str,
    reload: &'static str,
    more_tools: &'static str,
    save_page: &'static str,
    create_shortcut: &'static str,
    name_window: &'static str,
    developer_tools: &'static str,
    delete: &'static str,
    show_bookmarks: &'static str,
    show_full_urls: &'static str,
    people: &'static str,
    pedro: &'static str,
    colm: &'static str,
}

const TRANSLATIONS: Translations<ContextMenuCopy> = Translations {
    en: ContextMenuCopy {
        right_click: "Right click here",
        long_press: "Long press here",
        navigation: "Navigation",
        back: "Back",
        forward: "Forward",
        reload: "Reload",
        more_tools: "More Tools",
        save_page: "Save Page...",
        create_shortcut: "Create Shortcut...",
        name_window: "Name Window...",
        developer_tools: "Developer Tools",
        delete: "Delete",
        show_bookmarks: "Show Bookmarks",
        show_full_urls: "Show Full URLs",
        people: "People",
        pedro: "Pedro Duarte",
        colm: "Colm Tuite",
    },
    ar: ContextMenuCopy {
        right_click: "انقر بزر الماوس الأيمن هنا",
        long_press: "اضغط مطولاً هنا",
        navigation: "التنقل",
        back: "رجوع",
        forward: "تقدم",
        reload: "إعادة تحميل",
        more_tools: "المزيد من الأدوات",
        save_page: "حفظ الصفحة...",
        create_shortcut: "إنشاء اختصار...",
        name_window: "تسمية النافذة...",
        developer_tools: "أدوات المطور",
        delete: "حذف",
        show_bookmarks: "إظهار الإشارات المرجعية",
        show_full_urls: "إظهار عناوين URL الكاملة",
        people: "الأشخاص",
        pedro: "Pedro Duarte",
        colm: "Colm Tuite",
    },
    he: ContextMenuCopy {
        right_click: "לחץ לחיצה ימנית כאן",
        long_press: "לחץ לחיצה ארוכה כאן",
        navigation: "ניווט",
        back: "חזור",
        forward: "קדימה",
        reload: "רענן",
        more_tools: "כלים נוספים",
        save_page: "שמור עמוד...",
        create_shortcut: "צור קיצור דרך...",
        name_window: "שם חלון...",
        developer_tools: "כלי מפתח",
        delete: "מחק",
        show_bookmarks: "הצג סימניות",
        show_full_urls: "הצג כתובות URL מלאות",
        people: "אנשים",
        pedro: "Pedro Duarte",
        colm: "Colm Tuite",
    },
};

#[component]
pub fn ContextMenuRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir();
    let dir_str = lang.dir_str();
    let data_lang = (dir == Direction::Rtl).then_some(lang.code());
    let mut show_bookmarks = use_signal(|| CheckedState::Checked);
    let mut show_full_urls = use_signal(|| CheckedState::Unchecked);
    let mut people = use_signal(|| "pedro".to_string());

    rsx! {
        ContextMenu::Root {
            dir: Some(dir),
            ContextMenu::Trigger {
                class: "flex aspect-video w-full max-w-xs items-center justify-center rounded-xl border border-dashed text-sm",
                span { class: "pointer-coarse:hidden", "{t.right_click}" }
                span { class: "hidden pointer-coarse:inline-block", "{t.long_press}" }
            }
            ContextMenu::Content {
                class: "w-48",
                dir: Some(dir),
                "dir": dir_str,
                "data-lang": data_lang,
                ContextMenu::Group {
                    ContextMenu::Sub {
                        ContextMenu::SubTrigger { "{t.navigation}" }
                        ContextMenu::SubContent {
                            class: "w-44",
                            "dir": dir_str,
                            "data-lang": data_lang,
                            ContextMenu::Group {
                                ContextMenu::Item {
                                    ArrowLeft { class: "cn-rtl-flip size-4", "aria-hidden": "true" }
                                    "{t.back}"
                                    ContextMenu::Shortcut { "⌘[" }
                                }
                                ContextMenu::Item {
                                    disabled: true,
                                    ArrowRight { class: "cn-rtl-flip size-4", "aria-hidden": "true" }
                                    "{t.forward}"
                                    ContextMenu::Shortcut { "⌘]" }
                                }
                                ContextMenu::Item {
                                    RotateCw { class: "size-4", "aria-hidden": "true" }
                                    "{t.reload}"
                                    ContextMenu::Shortcut { "⌘R" }
                                }
                            }
                        }
                    }
                    ContextMenu::Sub {
                        ContextMenu::SubTrigger { "{t.more_tools}" }
                        ContextMenu::SubContent {
                            class: "w-44",
                            "dir": dir_str,
                            "data-lang": data_lang,
                            ContextMenu::Group {
                                ContextMenu::Item { "{t.save_page}" }
                                ContextMenu::Item { "{t.create_shortcut}" }
                                ContextMenu::Item { "{t.name_window}" }
                            }
                            ContextMenu::Separator {}
                            ContextMenu::Group {
                                ContextMenu::Item { "{t.developer_tools}" }
                            }
                            ContextMenu::Separator {}
                            ContextMenu::Group {
                                ContextMenu::Item {
                                    variant: ContextMenuItemVariant::Destructive,
                                    "{t.delete}"
                                }
                            }
                        }
                    }
                }
                ContextMenu::Separator {}
                ContextMenu::Group {
                    ContextMenu::CheckboxItem {
                        checked: Some(show_bookmarks()),
                        on_checked_change: move |next| show_bookmarks.set(next),
                        "{t.show_bookmarks}"
                    }
                    ContextMenu::CheckboxItem {
                        checked: Some(show_full_urls()),
                        on_checked_change: move |next| show_full_urls.set(next),
                        "{t.show_full_urls}"
                    }
                }
                ContextMenu::Separator {}
                ContextMenu::Group {
                    ContextMenu::RadioGroup {
                        value: people(),
                        on_value_change: move |next| people.set(next),
                        ContextMenu::Label { "{t.people}" }
                        ContextMenu::RadioItem { value: "pedro", "{t.pedro}" }
                        ContextMenu::RadioItem { value: "colm", "{t.colm}" }
                    }
                }
            }
        }
    }
}
