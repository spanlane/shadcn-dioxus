use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Archive, ArrowLeft, CalendarPlus, Clock, Ellipsis, ListFilter, MailCheck, Tag, Trash,
};
use shadcn_dioxus::{
    Button, ButtonGroup, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuAlign,
    DropdownMenuItemVariant,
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
        ButtonGroup::Root {
            nested: true,
            "dir": lang.dir_str(),
            ButtonGroup::Root { class: "hidden sm:flex",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    "aria-label": "{t.go_back}",
                    ArrowLeft { class: "rtl:rotate-180", "aria-hidden": "true" }
                }
            }
            ButtonGroup::Root {
                Button { variant: ButtonVariant::Outline, "{t.archive}" }
                Button { variant: ButtonVariant::Outline, "{t.report}" }
            }
            ButtonGroup::Root {
                Button { variant: ButtonVariant::Outline, "{t.snooze}" }
                DropdownMenu::Root {
                    dir: Some(lang.dir()),
                    DropdownMenu::Trigger {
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
                    DropdownMenu::Content {
                        align: DropdownMenuAlign::End,
                        class: "w-40",
                        "dir": lang.dir_str(),
                        DropdownMenu::Group {
                            DropdownMenu::Item {
                                MailCheck { "aria-hidden": "true" }
                                "{t.mark_as_read}"
                            }
                            DropdownMenu::Item {
                                Archive { "aria-hidden": "true" }
                                "{t.archive}"
                            }
                        }
                        DropdownMenu::Separator {}
                        DropdownMenu::Group {
                            DropdownMenu::Item {
                                Clock { "aria-hidden": "true" }
                                "{t.snooze}"
                            }
                            DropdownMenu::Item {
                                CalendarPlus { "aria-hidden": "true" }
                                "{t.add_to_calendar}"
                            }
                            DropdownMenu::Item {
                                ListFilter { "aria-hidden": "true" }
                                "{t.add_to_list}"
                            }
                            DropdownMenu::Sub {
                                DropdownMenu::SubTrigger {
                                    Tag { "aria-hidden": "true" }
                                    "{t.label_as}"
                                }
                                DropdownMenu::Portal {
                                    DropdownMenu::SubContent { "dir": lang.dir_str(),
                                        DropdownMenu::RadioGroup {
                                            value: label(),
                                            on_value_change: move |next: String| label.set(next),
                                            DropdownMenu::RadioItem { value: "personal", "{t.personal}" }
                                            DropdownMenu::RadioItem { value: "work", "{t.work}" }
                                            DropdownMenu::RadioItem { value: "other", "{t.other}" }
                                        }
                                    }
                                }
                            }
                        }
                        DropdownMenu::Separator {}
                        DropdownMenu::Group {
                            DropdownMenu::Item { variant: DropdownMenuItemVariant::Destructive,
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
