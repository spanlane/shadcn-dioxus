use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use shadcn_dioxus::{
    ButtonVariant, Field, InputGroup, InputGroupAddonAlign, InputGroupButtonSize, Spinner,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    placeholder: &'static str,
    results: &'static str,
    searching: &'static str,
    saving: &'static str,
    saving_changes: &'static str,
    textarea_label: &'static str,
    textarea_placeholder: &'static str,
    character_count: &'static str,
    post: &'static str,
    textarea_description: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        placeholder: "Search...",
        results: "12 results",
        searching: "Searching...",
        saving: "Saving...",
        saving_changes: "Saving changes...",
        textarea_label: "Textarea",
        textarea_placeholder: "Write a comment...",
        character_count: "0/280",
        post: "Post",
        textarea_description: "Footer positioned below the textarea.",
    },
    ar: Strings {
        placeholder: "بحث...",
        results: "١٢ نتيجة",
        searching: "جاري البحث...",
        saving: "جاري الحفظ...",
        saving_changes: "جاري حفظ التغييرات...",
        textarea_label: "منطقة النص",
        textarea_placeholder: "اكتب تعليقًا...",
        character_count: "٠/٢٨٠",
        post: "نشر",
        textarea_description: "تذييل موضع أسفل منطقة النص.",
    },
    he: Strings {
        placeholder: "חפש...",
        results: "12 תוצאות",
        searching: "מחפש...",
        saving: "שומר...",
        saving_changes: "שומר שינויים...",
        textarea_label: "אזור טקסט",
        textarea_placeholder: "כתוב תגובה...",
        character_count: "0/280",
        post: "פרסם",
        textarea_description: "כותרת תחתונה ממוקמת מתחת לאזור הטקסט.",
    },
};

#[component]
pub fn InputGroupRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();

    rsx! {
        div {
            class: "grid w-full max-w-sm gap-6",
            dir: dir_str,
            InputGroup::Root {
                class: "max-w-xs",
                InputGroup::Input { placeholder: t.placeholder }
                InputGroup::Addon {
                    Search { class: "size-4", "aria-hidden": "true" }
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    "{t.results}"
                }
            }
            InputGroup::Root {
                InputGroup::Input { placeholder: t.searching }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    Spinner {}
                }
            }
            InputGroup::Root {
                InputGroup::Input { placeholder: t.saving_changes }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    InputGroup::Text { "{t.saving}" }
                    Spinner {}
                }
            }
            Field::Group {
                class: "max-w-sm",
                Field::Root {
                    Field::Label { r#for: "rtl-textarea", "{t.textarea_label}" }
                    InputGroup::Root {
                        has_block_addon: true,
                        has_textarea: true,
                        InputGroup::Textarea {
                            id: "rtl-textarea",
                            placeholder: t.textarea_placeholder,
                        }
                        InputGroup::Addon {
                            align: InputGroupAddonAlign::BlockEnd,
                            InputGroup::Text { "{t.character_count}" }
                            InputGroup::Button {
                                variant: ButtonVariant::Default,
                                size: InputGroupButtonSize::Sm,
                                class: "ms-auto",
                                "{t.post}"
                            }
                        }
                    }
                    Field::Description { "{t.textarea_description}" }
                }
            }
        }
    }
}
