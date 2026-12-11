use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Tooltip, TooltipContent, TooltipProvider, TooltipSide, TooltipTrigger,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    content: &'static str,
    left: &'static str,
    top: &'static str,
    bottom: &'static str,
    right: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        content: "Add to library",
        left: "Left",
        top: "Top",
        bottom: "Bottom",
        right: "Right",
    },
    ar: Strings {
        content: "إضافة إلى المكتبة",
        left: "يسار",
        top: "أعلى",
        bottom: "أسفل",
        right: "يمين",
    },
    he: Strings {
        content: "הוסף לספרייה",
        left: "שמאל",
        top: "למעלה",
        bottom: "למטה",
        right: "ימין",
    },
};

#[component]
pub fn TooltipRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();
    let sides = [
        (TooltipSide::Left, t.left),
        (TooltipSide::Top, t.top),
        (TooltipSide::Bottom, t.bottom),
        (TooltipSide::Right, t.right),
    ];

    rsx! {
        TooltipProvider {
            div {
                class: "flex flex-wrap gap-2",
                dir: dir_str,
                for (side, label) in sides {
                    Tooltip {
                        key: "{label}",
                        TooltipTrigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        class: "w-fit",
                                        attributes: attrs,
                                        "{label}"
                                    }
                                }
                            }),
                        }
                        TooltipContent {
                            side: side,
                            dir: dir_str,
                            "{t.content}"
                        }
                    }
                }
            }
        }
    }
}
