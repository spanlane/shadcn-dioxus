use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Direction, Field, FieldGroup, FieldLabel, Input, Sheet, SheetClose,
    SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle, SheetTrigger,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct SheetCopy {
    open: &'static str,
    edit_profile: &'static str,
    description: &'static str,
    name: &'static str,
    username: &'static str,
    save: &'static str,
    close: &'static str,
}

const TRANSLATIONS: Translations<SheetCopy> = Translations {
    en: SheetCopy {
        open: "Open",
        edit_profile: "Edit profile",
        description: "Make changes to your profile here. Click save when you're done.",
        name: "Name",
        username: "Username",
        save: "Save changes",
        close: "Close",
    },
    ar: SheetCopy {
        open: "فتح",
        edit_profile: "تعديل الملف الشخصي",
        description: "قم بإجراء تغييرات على ملفك الشخصي هنا. انقر حفظ عند الانتهاء.",
        name: "الاسم",
        username: "اسم المستخدم",
        save: "حفظ التغييرات",
        close: "إغلاق",
    },
    he: SheetCopy {
        open: "פתח",
        edit_profile: "עריכת פרופיל",
        description: "בצע שינויים בפרופיל שלך כאן. לחץ שמור כשתסיים.",
        name: "שם",
        username: "שם משתמש",
        save: "שמור שינויים",
        close: "סגור",
    },
};

#[component]
pub fn SheetRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir();
    let dir_str = lang.dir_str();
    let data_lang = (dir == Direction::Rtl).then_some(lang.code());
    let side = if dir == Direction::Rtl {
        SheetSide::Left
    } else {
        SheetSide::Right
    };
    let mut name = use_signal(|| "Pedro Duarte".to_string());
    let mut username = use_signal(|| "@peduarte".to_string());

    let open_label = t.open;
    let save_label = t.save;
    let close_label = t.close;

    rsx! {
        Sheet {
            SheetTrigger {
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
            SheetContent {
                side: side,
                "dir": dir_str,
                "data-lang": data_lang,
                SheetHeader {
                    SheetTitle { "{t.edit_profile}" }
                    SheetDescription { "{t.description}" }
                }
                FieldGroup {
                    class: "px-4",
                    Field {
                        FieldLabel { r#for: "sheet-rtl-name", "{t.name}" }
                        Input {
                            id: "sheet-rtl-name",
                            value: "{name}",
                            oninput: move |evt: FormEvent| name.set(evt.value()),
                        }
                    }
                    Field {
                        FieldLabel { r#for: "sheet-rtl-username", "{t.username}" }
                        Input {
                            id: "sheet-rtl-username",
                            value: "{username}",
                            oninput: move |evt: FormEvent| username.set(evt.value()),
                        }
                    }
                }
                SheetFooter {
                    SheetClose {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    attributes: attrs,
                                    "{save_label}"
                                }
                            }
                        }),
                    }
                    SheetClose {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    attributes: attrs,
                                    "{close_label}"
                                }
                            }
                        }),
                    }
                }
            }
        }
    }
}
