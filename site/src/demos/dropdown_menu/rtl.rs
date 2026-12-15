use dioxus::prelude::*;
use dioxus_icons::lucide::{CreditCard, Settings, User};
use shadcn_dioxus::{
    Button, ButtonVariant, CheckedState, Direction, DropdownMenu, DropdownMenuItemVariant,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    open: &'static str,
    account: &'static str,
    profile: &'static str,
    billing: &'static str,
    settings: &'static str,
    logout: &'static str,
    team: &'static str,
    invite_users: &'static str,
    email: &'static str,
    message: &'static str,
    more: &'static str,
    calendar: &'static str,
    chat: &'static str,
    webhook: &'static str,
    advanced: &'static str,
    new_team: &'static str,
    view: &'static str,
    status_bar: &'static str,
    activity_bar: &'static str,
    panel: &'static str,
    position: &'static str,
    top: &'static str,
    bottom: &'static str,
    right: &'static str,
    left: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        open: "Open",
        account: "Account",
        profile: "Profile",
        billing: "Billing",
        settings: "Settings",
        logout: "Log out",
        team: "Team",
        invite_users: "Invite users",
        email: "Email",
        message: "Message",
        more: "More",
        calendar: "Calendar",
        chat: "Chat",
        webhook: "Webhook",
        advanced: "Advanced...",
        new_team: "New Team",
        view: "View",
        status_bar: "Status Bar",
        activity_bar: "Activity Bar",
        panel: "Panel",
        position: "Position",
        top: "Top",
        bottom: "Bottom",
        right: "Right",
        left: "Left",
    },
    ar: Strings {
        open: "افتح القائمة",
        account: "الحساب",
        profile: "الملف الشخصي",
        billing: "الفوترة",
        settings: "الإعدادات",
        logout: "تسجيل الخروج",
        team: "الفريق",
        invite_users: "دعوة المستخدمين",
        email: "البريد الإلكتروني",
        message: "رسالة",
        more: "المزيد",
        calendar: "تقويم",
        chat: "دردشة",
        webhook: "خطاف ويب",
        advanced: "متقدم...",
        new_team: "فريق جديد",
        view: "عرض",
        status_bar: "شريط الحالة",
        activity_bar: "شريط النشاط",
        panel: "اللوحة",
        position: "الموضع",
        top: "أعلى",
        bottom: "أسفل",
        right: "يمين",
        left: "يسار",
    },
    he: Strings {
        open: "פתח תפריט",
        account: "חשבון",
        profile: "פרופיל",
        billing: "חיוב",
        settings: "הגדרות",
        logout: "התנתק",
        team: "הצוות",
        invite_users: "הזמן משתמשים",
        email: "אימייל",
        message: "הודעה",
        more: "עוד",
        calendar: "יומן",
        chat: "צ'אט",
        webhook: "Webhook",
        advanced: "מתקדם...",
        new_team: "צוות חדש",
        view: "תצוגה",
        status_bar: "שורת סטטוס",
        activity_bar: "שורת פעילות",
        panel: "לוח",
        position: "מיקום",
        top: "למעלה",
        bottom: "למטה",
        right: "ימין",
        left: "שמאל",
    },
};

#[component]
pub fn DropdownMenuRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir();
    let dir_str = lang.dir_str();
    let data_lang = if dir == Direction::Rtl {
        Some(lang.code())
    } else {
        None
    };

    let mut show_status_bar = use_signal(|| CheckedState::Checked);
    let mut show_activity_bar = use_signal(|| CheckedState::Unchecked);
    let mut show_panel = use_signal(|| CheckedState::Unchecked);
    let mut position = use_signal(|| "bottom".to_string());

    rsx! {
        DropdownMenu::Root {
            dir: Some(dir),
            DropdownMenu::Trigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "{t.open}"
                        }
                    }
                }),
            }
            DropdownMenu::Content {
                class: "w-44",
                dir: Some(dir),
                "data-lang": data_lang,
                DropdownMenu::Group {
                    DropdownMenu::Sub {
                        DropdownMenu::SubTrigger { "{t.account}" }
                        DropdownMenu::Portal {
                            DropdownMenu::SubContent {
                                "dir": dir_str,
                                "data-lang": data_lang,
                                DropdownMenu::Group {
                                    DropdownMenu::Item {
                                        User { class: "size-4", "aria-hidden": "true" }
                                        "{t.profile}"
                                    }
                                    DropdownMenu::Item {
                                        CreditCard { class: "size-4", "aria-hidden": "true" }
                                        "{t.billing}"
                                    }
                                    DropdownMenu::Item {
                                        Settings { class: "size-4", "aria-hidden": "true" }
                                        "{t.settings}"
                                    }
                                }
                            }
                        }
                    }
                }
                DropdownMenu::Separator {}
                DropdownMenu::Group {
                    DropdownMenu::Label { "{t.team}" }
                    DropdownMenu::Item { "{t.team}" }
                    DropdownMenu::Sub {
                        DropdownMenu::SubTrigger { "{t.invite_users}" }
                        DropdownMenu::Portal {
                            DropdownMenu::SubContent {
                                "dir": dir_str,
                                "data-lang": data_lang,
                                DropdownMenu::Item { "{t.email}" }
                                DropdownMenu::Item { "{t.message}" }
                                DropdownMenu::Sub {
                                    DropdownMenu::SubTrigger { "{t.more}" }
                                    DropdownMenu::Portal {
                                        DropdownMenu::SubContent {
                                            "dir": dir_str,
                                            "data-lang": data_lang,
                                            DropdownMenu::Item { "{t.calendar}" }
                                            DropdownMenu::Item { "{t.chat}" }
                                            DropdownMenu::Separator {}
                                            DropdownMenu::Item { "{t.webhook}" }
                                        }
                                    }
                                }
                                DropdownMenu::Separator {}
                                DropdownMenu::Item { "{t.advanced}" }
                            }
                        }
                    }
                    DropdownMenu::Item {
                        "{t.new_team}"
                        DropdownMenu::Shortcut { "⌘+T" }
                    }
                }
                DropdownMenu::Separator {}
                DropdownMenu::Group {
                    DropdownMenu::Label { "{t.view}" }
                    DropdownMenu::CheckboxItem {
                        checked: Some(show_status_bar()),
                        on_checked_change: move |next: CheckedState| show_status_bar.set(next),
                        "{t.status_bar}"
                    }
                    DropdownMenu::CheckboxItem {
                        checked: Some(show_activity_bar()),
                        on_checked_change: move |next: CheckedState| show_activity_bar.set(next),
                        "{t.activity_bar}"
                    }
                    DropdownMenu::CheckboxItem {
                        checked: Some(show_panel()),
                        on_checked_change: move |next: CheckedState| show_panel.set(next),
                        "{t.panel}"
                    }
                }
                DropdownMenu::Separator {}
                DropdownMenu::Group {
                    DropdownMenu::Label { "{t.position}" }
                    DropdownMenu::RadioGroup {
                        value: position(),
                        on_value_change: move |next: String| position.set(next),
                        DropdownMenu::RadioItem { value: "top", "{t.top}" }
                        DropdownMenu::RadioItem { value: "bottom", "{t.bottom}" }
                        DropdownMenu::RadioItem { value: "right", "{t.right}" }
                        DropdownMenu::RadioItem { value: "left", "{t.left}" }
                    }
                }
                DropdownMenu::Separator {}
                DropdownMenu::Group {
                    DropdownMenu::Item {
                        variant: DropdownMenuItemVariant::Destructive,
                        "{t.logout}"
                    }
                }
            }
        }
    }
}
