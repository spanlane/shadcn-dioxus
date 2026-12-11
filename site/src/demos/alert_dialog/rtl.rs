use dioxus::prelude::*;
use dioxus_icons::lucide::Bluetooth;
use shadcn_dioxus::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogMedia, AlertDialogSize, AlertDialogTitle,
    AlertDialogTrigger, Button, ButtonVariant, Direction,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct AlertDialogCopy {
    show_dialog: &'static str,
    show_dialog_sm: &'static str,
    title: &'static str,
    description: &'static str,
    cancel: &'static str,
    continue_label: &'static str,
    small_title: &'static str,
    small_description: &'static str,
    dont_allow: &'static str,
    allow: &'static str,
}

const TRANSLATIONS: Translations<AlertDialogCopy> = Translations {
    en: AlertDialogCopy {
        show_dialog: "Show Dialog",
        show_dialog_sm: "Show Dialog (sm)",
        title: "Are you absolutely sure?",
        description: "This action cannot be undone. This will permanently delete your account from our servers.",
        cancel: "Cancel",
        continue_label: "Continue",
        small_title: "Allow accessory to connect?",
        small_description: "Do you want to allow the USB accessory to connect to this device?",
        dont_allow: "Don't allow",
        allow: "Allow",
    },
    ar: AlertDialogCopy {
        show_dialog: "إظهار الحوار",
        show_dialog_sm: "إظهار الحوار (صغير)",
        title: "هل أنت متأكد تمامًا؟",
        description: "لا يمكن التراجع عن هذا الإجراء. سيؤدي هذا إلى حذف حسابك نهائيًا من خوادمنا.",
        cancel: "إلغاء",
        continue_label: "متابعة",
        small_title: "السماح للملحق بالاتصال؟",
        small_description: "هل تريد السماح لملحق USB بالاتصال بهذا الجهاز؟",
        dont_allow: "عدم السماح",
        allow: "السماح",
    },
    he: AlertDialogCopy {
        show_dialog: "הצג דיאלוג",
        show_dialog_sm: "הצג דיאלוג (קטן)",
        title: "האם אתה בטוח לחלוטין?",
        description: "פעולה זו לא ניתנת לביטול. זה ימחק לצמיתות את החשבון שלך מהשרתים שלנו.",
        cancel: "ביטול",
        continue_label: "המשך",
        small_title: "לאפשר להתקן להתחבר?",
        small_description: "האם אתה רוצה לאפשר להתקן USB להתחבר למכשיר זה?",
        dont_allow: "אל תאפשר",
        allow: "אפשר",
    },
};

#[component]
pub fn AlertDialogRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let copy = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();
    let data_lang = (lang.dir() == Direction::Rtl).then_some(lang.code());
    let show_dialog = copy.show_dialog;
    let show_dialog_sm = copy.show_dialog_sm;

    rsx! {
        div { class: "flex gap-4", dir: "{dir_str}",
            AlertDialog {
                AlertDialogTrigger {
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Outline,
                                attributes: attrs,
                                "{show_dialog}"
                            }
                        }
                    }),
                }
                AlertDialogContent {
                    dir: "{dir_str}",
                    "data-lang": data_lang,
                    AlertDialogHeader {
                        AlertDialogTitle { "{copy.title}" }
                        AlertDialogDescription { "{copy.description}" }
                    }
                    AlertDialogFooter {
                        AlertDialogCancel { "{copy.cancel}" }
                        AlertDialogAction { "{copy.continue_label}" }
                    }
                }
            }
            AlertDialog {
                AlertDialogTrigger {
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Outline,
                                attributes: attrs,
                                "{show_dialog_sm}"
                            }
                        }
                    }),
                }
                AlertDialogContent {
                    size: AlertDialogSize::Sm,
                    dir: "{dir_str}",
                    "data-lang": data_lang,
                    AlertDialogHeader {
                        AlertDialogMedia {
                            Bluetooth { class: "size-6", "aria-hidden": "true" }
                        }
                        AlertDialogTitle { "{copy.small_title}" }
                        AlertDialogDescription { "{copy.small_description}" }
                    }
                    AlertDialogFooter {
                        AlertDialogCancel { "{copy.dont_allow}" }
                        AlertDialogAction { "{copy.allow}" }
                    }
                }
            }
        }
    }
}
