use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter,
    DialogHeader, DialogTitle, DialogTrigger, Direction, Field, FieldGroup, Input, Label,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct DialogCopy {
    open_dialog: &'static str,
    edit_profile: &'static str,
    description: &'static str,
    name: &'static str,
    username: &'static str,
    cancel: &'static str,
    save_changes: &'static str,
}

const TRANSLATIONS: Translations<DialogCopy> = Translations {
    en: DialogCopy {
        open_dialog: "Open Dialog",
        edit_profile: "Edit profile",
        description: "Make changes to your profile here. Click save when you're done.",
        name: "Name",
        username: "Username",
        cancel: "Cancel",
        save_changes: "Save changes",
    },
    ar: DialogCopy {
        open_dialog: "فتح الحوار",
        edit_profile: "تعديل الملف الشخصي",
        description: "قم بإجراء تغييرات على ملفك الشخصي هنا. انقر فوق حفظ عند الانتهاء.",
        name: "الاسم",
        username: "اسم المستخدم",
        cancel: "إلغاء",
        save_changes: "حفظ التغييرات",
    },
    he: DialogCopy {
        open_dialog: "פתח דיאלוג",
        edit_profile: "ערוך פרופיל",
        description: "בצע שינויים בפרופיל שלך כאן. לחץ על שמור כשתסיים.",
        name: "שם",
        username: "שם משתמש",
        cancel: "בטל",
        save_changes: "שמור שינויים",
    },
};

#[component]
pub fn DialogRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();
    let data_lang = (lang.dir() == Direction::Rtl).then_some(lang.code());
    let mut name = use_signal(|| "Pedro Duarte".to_string());
    let mut username = use_signal(|| "@peduarte".to_string());

    let open_label = t.open_dialog;
    let cancel_label = t.cancel;
    let save_label = t.save_changes;

    rsx! {
        Dialog {
            DialogTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "{open_label}"
                        }
                    }
                }),
            }
            DialogContent {
                class: "sm:max-w-sm",
                "dir": dir_str,
                "data-lang": data_lang,
                DialogHeader {
                    DialogTitle { "{t.edit_profile}" }
                    DialogDescription { "{t.description}" }
                }
                FieldGroup {
                    Field {
                        Label { r#for: "dialog-rtl-name", "{t.name}" }
                        Input {
                            id: "dialog-rtl-name",
                            value: "{name}",
                            oninput: move |evt: FormEvent| name.set(evt.value()),
                        }
                    }
                    Field {
                        Label { r#for: "dialog-rtl-username", "{t.username}" }
                        Input {
                            id: "dialog-rtl-username",
                            value: "{username}",
                            oninput: move |evt: FormEvent| username.set(evt.value()),
                        }
                    }
                }
                DialogFooter {
                    DialogClose {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    attributes: attrs,
                                    "{cancel_label}"
                                }
                            }
                        }),
                    }
                    DialogClose {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    attributes: attrs,
                                    "{save_label}"
                                }
                            }
                        }),
                    }
                }
            }
        }
    }
}
