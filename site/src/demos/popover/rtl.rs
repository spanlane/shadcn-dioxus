use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Popover, PopoverContent, PopoverDescription, PopoverHeader,
    PopoverSide, PopoverTitle, PopoverTrigger,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    title: &'static str,
    description: &'static str,
    left: &'static str,
    top: &'static str,
    bottom: &'static str,
    right: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        title: "Dimensions",
        description: "Set the dimensions for the layer.",
        left: "Left",
        top: "Top",
        bottom: "Bottom",
        right: "Right",
    },
    ar: Strings {
        title: "الأبعاد",
        description: "تعيين الأبعاد للطبقة.",
        left: "يسار",
        top: "أعلى",
        bottom: "أسفل",
        right: "يمين",
    },
    he: Strings {
        title: "מימדים",
        description: "הגדר את המימדים לשכבה.",
        left: "שמאל",
        top: "למעלה",
        bottom: "למטה",
        right: "ימין",
    },
};

#[component]
pub fn PopoverRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();
    let sides = [
        ("left", PopoverSide::Left, t.left),
        ("top", PopoverSide::Top, t.top),
        ("bottom", PopoverSide::Bottom, t.bottom),
        ("right", PopoverSide::Right, t.right),
    ];

    rsx! {
        div { class: "flex flex-wrap justify-center gap-2",
            for (key, side, label) in sides {
                Popover { key: "{key}",
                    PopoverTrigger {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    attributes: attrs,
                                    "{label}"
                                }
                            }
                        }),
                    }
                    PopoverContent { side: Some(side), "dir": dir_str,
                        PopoverHeader {
                            PopoverTitle { "{t.title}" }
                            PopoverDescription { "{t.description}" }
                        }
                    }
                }
            }
        }
    }
}
