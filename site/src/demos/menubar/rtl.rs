use dioxus::prelude::*;
use shadcn_dioxus::{CheckedState, Menubar};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    file: &'static str,
    new_tab: &'static str,
    new_window: &'static str,
    new_incognito_window: &'static str,
    share: &'static str,
    email_link: &'static str,
    messages: &'static str,
    notes: &'static str,
    print: &'static str,
    edit: &'static str,
    undo: &'static str,
    redo: &'static str,
    find: &'static str,
    search_the_web: &'static str,
    find_item: &'static str,
    find_next: &'static str,
    find_previous: &'static str,
    cut: &'static str,
    copy: &'static str,
    paste: &'static str,
    view: &'static str,
    bookmarks_bar: &'static str,
    full_urls: &'static str,
    reload: &'static str,
    force_reload: &'static str,
    toggle_fullscreen: &'static str,
    hide_sidebar: &'static str,
    profiles: &'static str,
    edit_profile: &'static str,
    add_profile: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        file: "File",
        new_tab: "New Tab",
        new_window: "New Window",
        new_incognito_window: "New Incognito Window",
        share: "Share",
        email_link: "Email link",
        messages: "Messages",
        notes: "Notes",
        print: "Print...",
        edit: "Edit",
        undo: "Undo",
        redo: "Redo",
        find: "Find",
        search_the_web: "Search the web",
        find_item: "Find...",
        find_next: "Find Next",
        find_previous: "Find Previous",
        cut: "Cut",
        copy: "Copy",
        paste: "Paste",
        view: "View",
        bookmarks_bar: "Bookmarks Bar",
        full_urls: "Full URLs",
        reload: "Reload",
        force_reload: "Force Reload",
        toggle_fullscreen: "Toggle Fullscreen",
        hide_sidebar: "Hide Sidebar",
        profiles: "Profiles",
        edit_profile: "Edit...",
        add_profile: "Add Profile...",
    },
    ar: Strings {
        file: "ملف",
        new_tab: "علامة تبويب جديدة",
        new_window: "نافذة جديدة",
        new_incognito_window: "نافذة التصفح المتخفي الجديدة",
        share: "مشاركة",
        email_link: "رابط البريد الإلكتروني",
        messages: "الرسائل",
        notes: "الملاحظات",
        print: "طباعة...",
        edit: "تعديل",
        undo: "تراجع",
        redo: "إعادة",
        find: "بحث",
        search_the_web: "البحث على الويب",
        find_item: "بحث...",
        find_next: "البحث التالي",
        find_previous: "البحث السابق",
        cut: "قص",
        copy: "نسخ",
        paste: "لصق",
        view: "عرض",
        bookmarks_bar: "شريط الإشارات المرجعية",
        full_urls: "عناوين URL الكاملة",
        reload: "إعادة تحميل",
        force_reload: "إعادة تحميل قسري",
        toggle_fullscreen: "تبديل وضع ملء الشاشة",
        hide_sidebar: "إخفاء الشريط الجانبي",
        profiles: "الملفات الشخصية",
        edit_profile: "تعديل...",
        add_profile: "إضافة ملف شخصي...",
    },
    he: Strings {
        file: "קובץ",
        new_tab: "כרטיסייה חדשה",
        new_window: "חלון חדש",
        new_incognito_window: "חלון גלישה בסתר חדש",
        share: "שתף",
        email_link: "קישור אימייל",
        messages: "הודעות",
        notes: "הערות",
        print: "הדפס...",
        edit: "ערוך",
        undo: "בטל",
        redo: "בצע שוב",
        find: "מצא",
        search_the_web: "חפש באינטרנט",
        find_item: "מצא...",
        find_next: "מצא הבא",
        find_previous: "מצא הקודם",
        cut: "גזור",
        copy: "העתק",
        paste: "הדבק",
        view: "תצוגה",
        bookmarks_bar: "סרגל סימניות",
        full_urls: "כתובות URL מלאות",
        reload: "רענן",
        force_reload: "רענן בכוח",
        toggle_fullscreen: "החלף מסך מלא",
        hide_sidebar: "הסתר סרגל צד",
        profiles: "פרופילים",
        edit_profile: "ערוך...",
        add_profile: "הוסף פרופיל...",
    },
};

#[component]
pub fn MenubarRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir();
    let dir_str = lang.dir_str();

    let mut bookmarks_bar = use_signal(|| CheckedState::Unchecked);
    let mut full_urls = use_signal(|| CheckedState::Checked);
    let mut profile = use_signal(|| "benoit".to_string());

    rsx! {
        Menubar::Root { class: "w-72", dir: Some(dir),
            Menubar::Menu { value: "file",
                Menubar::Trigger { "{t.file}" }
                Menubar::Content { dir: Some(dir), "dir": dir_str,
                    Menubar::Group {
                        Menubar::Item {
                            "{t.new_tab}"
                            Menubar::Shortcut { "⌘T" }
                        }
                        Menubar::Item {
                            "{t.new_window}"
                            Menubar::Shortcut { "⌘N" }
                        }
                        Menubar::Item { disabled: true, "{t.new_incognito_window}" }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Sub {
                            Menubar::SubTrigger { "{t.share}" }
                            Menubar::SubContent { "dir": dir_str,
                                Menubar::Group {
                                    Menubar::Item { "{t.email_link}" }
                                    Menubar::Item { "{t.messages}" }
                                    Menubar::Item { "{t.notes}" }
                                }
                            }
                        }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Item {
                            "{t.print}"
                            Menubar::Shortcut { "⌘P" }
                        }
                    }
                }
            }
            Menubar::Menu { value: "edit",
                Menubar::Trigger { "{t.edit}" }
                Menubar::Content { dir: Some(dir), "dir": dir_str,
                    Menubar::Group {
                        Menubar::Item {
                            "{t.undo}"
                            Menubar::Shortcut { "⌘Z" }
                        }
                        Menubar::Item {
                            "{t.redo}"
                            Menubar::Shortcut { "⇧⌘Z" }
                        }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Sub {
                            Menubar::SubTrigger { "{t.find}" }
                            Menubar::SubContent { "dir": dir_str,
                                Menubar::Group {
                                    Menubar::Item { "{t.search_the_web}" }
                                }
                                Menubar::Separator {}
                                Menubar::Group {
                                    Menubar::Item { "{t.find_item}" }
                                    Menubar::Item { "{t.find_next}" }
                                    Menubar::Item { "{t.find_previous}" }
                                }
                            }
                        }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Item { "{t.cut}" }
                        Menubar::Item { "{t.copy}" }
                        Menubar::Item { "{t.paste}" }
                    }
                }
            }
            Menubar::Menu { value: "view",
                Menubar::Trigger { "{t.view}" }
                Menubar::Content { class: "w-44", dir: Some(dir), "dir": dir_str,
                    Menubar::Group {
                        Menubar::CheckboxItem {
                            checked: Some(bookmarks_bar()),
                            on_checked_change: move |next| bookmarks_bar.set(next),
                            "{t.bookmarks_bar}"
                        }
                        Menubar::CheckboxItem {
                            checked: Some(full_urls()),
                            on_checked_change: move |next| full_urls.set(next),
                            "{t.full_urls}"
                        }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Item { inset: true,
                            "{t.reload}"
                            Menubar::Shortcut { "⌘R" }
                        }
                        Menubar::Item { disabled: true, inset: true,
                            "{t.force_reload}"
                            Menubar::Shortcut { "⇧⌘R" }
                        }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Item { inset: true, "{t.toggle_fullscreen}" }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Item { inset: true, "{t.hide_sidebar}" }
                    }
                }
            }
            Menubar::Menu { value: "profiles",
                Menubar::Trigger { "{t.profiles}" }
                Menubar::Content { dir: Some(dir), "dir": dir_str,
                    Menubar::RadioGroup {
                        value: Some(profile()),
                        on_value_change: move |next| profile.set(next),
                        Menubar::RadioItem { value: "andy", "Andy" }
                        Menubar::RadioItem { value: "benoit", "Benoit" }
                        Menubar::RadioItem { value: "luis", "Luis" }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Item { inset: true, "{t.edit_profile}" }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Item { inset: true, "{t.add_profile}" }
                    }
                }
            }
        }
    }
}
