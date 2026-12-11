use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Archive, ArrowLeft, CalendarPlus, Clock, Ellipsis, ListFilter, MailCheck, Tag, Trash,
};
use shadcn_dioxus::{
    Button, ButtonGroup, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuAlign,
    DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuPortal, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger, DropdownMenuTrigger,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct ButtonGroupCopy {
    go_back: &'static str,
    more_options: &'static str,
    archive: &'static str,
    report: &'static str,
    snooze: &'static str,
    mark_as_read: &'static str,
    add_to_calendar: &'static str,
    add_to_list: &'static str,
    label_as: &'static str,
    personal: &'static str,
    work: &'static str,
    other: &'static str,
    trash: &'static str,
}

const TRANSLATIONS: Translations<ButtonGroupCopy> = Translations {
    en: ButtonGroupCopy {
        go_back: "Go Back",
        more_options: "More Options",
        archive: "Archive",
        report: "Report",
        snooze: "Snooze",
        mark_as_read: "Mark as Read",
        add_to_calendar: "Add to Calendar",
        add_to_list: "Add to List",
        label_as: "Label As...",
        personal: "Personal",
        work: "Work",
        other: "Other",
        trash: "Trash",
    },
    ar: ButtonGroupCopy {
        go_back: "رجوع",
        more_options: "المزيد من الخيارات",
        archive: "أرشفة",
        report: "تقرير",
        snooze: "تأجيل",
        mark_as_read: "وضع علامة كمقروء",
        add_to_calendar: "إضافة إلى التقويم",
        add_to_list: "إضافة إلى القائمة",
        label_as: "تصنيف كـ...",
        personal: "شخصي",
        work: "عمل",
        other: "آخر",
        trash: "سلة المهملات",
    },
    he: ButtonGroupCopy {
        go_back: "חזור",
        more_options: "אפשרויות נוספות",
        archive: "ארכיון",
        report: "דוח",
        snooze: "דחה",
        mark_as_read: "סמן כנקרא",
        add_to_calendar: "הוסף ליומן",
        add_to_list: "הוסף לרשימה",
        label_as: "תייג כ...",
        personal: "אישי",
        work: "עבודה",
        other: "אחר",
        trash: "אשפה",
    },
};

#[component]
pub fn ButtonGroupRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let mut label = use_signal(|| "personal".to_string());

    rsx! {
        ButtonGroup {
            nested: true,
            "dir": lang.dir_str(),
            ButtonGroup { class: "hidden sm:flex",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    "aria-label": "{t.go_back}",
                    ArrowLeft { class: "cn-rtl-flip", "aria-hidden": "true" }
                }
            }
            ButtonGroup {
                Button { variant: ButtonVariant::Outline, "{t.archive}" }
                Button { variant: ButtonVariant::Outline, "{t.report}" }
            }
            ButtonGroup {
                Button { variant: ButtonVariant::Outline, "{t.snooze}" }
                DropdownMenu {
                    dir: Some(lang.dir()),
                    DropdownMenuTrigger {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Icon,
                                    "aria-label": "{t.more_options}",
                                    attributes: attrs,
                                    Ellipsis { "aria-hidden": "true" }
                                }
                            }
                        }),
                    }
                    DropdownMenuContent {
                        align: DropdownMenuAlign::End,
                        class: "w-44",
                        "dir": lang.dir_str(),
                        DropdownMenuGroup {
                            DropdownMenuItem {
                                MailCheck { "aria-hidden": "true" }
                                "{t.mark_as_read}"
                            }
                            DropdownMenuItem {
                                Archive { "aria-hidden": "true" }
                                "{t.archive}"
                            }
                        }
                        DropdownMenuSeparator {}
                        DropdownMenuGroup {
                            DropdownMenuItem {
                                Clock { "aria-hidden": "true" }
                                "{t.snooze}"
                            }
                            DropdownMenuItem {
                                CalendarPlus { "aria-hidden": "true" }
                                "{t.add_to_calendar}"
                            }
                            DropdownMenuItem {
                                ListFilter { "aria-hidden": "true" }
                                "{t.add_to_list}"
                            }
                            DropdownMenuSub {
                                DropdownMenuSubTrigger {
                                    Tag { "aria-hidden": "true" }
                                    "{t.label_as}"
                                }
                                DropdownMenuPortal {
                                    DropdownMenuSubContent { "dir": lang.dir_str(),
                                        DropdownMenuRadioGroup {
                                            value: label(),
                                            on_value_change: move |next: String| label.set(next),
                                            DropdownMenuRadioItem { value: "personal", "{t.personal}" }
                                            DropdownMenuRadioItem { value: "work", "{t.work}" }
                                            DropdownMenuRadioItem { value: "other", "{t.other}" }
                                        }
                                    }
                                }
                            }
                        }
                        DropdownMenuSeparator {}
                        DropdownMenuGroup {
                            DropdownMenuItem { variant: DropdownMenuItemVariant::Destructive,
                                Trash { "aria-hidden": "true" }
                                "{t.trash}"
                            }
                        }
                    }
                }
            }
        }
    }
}
