use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, HoverCard, HoverCardContent, HoverCardSide, HoverCardTrigger,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    name: &'static str,
    price: &'static str,
    left: &'static str,
    top: &'static str,
    bottom: &'static str,
    right: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        name: "Wireless Headphones",
        price: "$99.99",
        left: "Left",
        top: "Top",
        bottom: "Bottom",
        right: "Right",
    },
    ar: Strings {
        name: "سماعات لاسلكية",
        price: "٩٩.٩٩ $",
        left: "يسار",
        top: "أعلى",
        bottom: "أسفل",
        right: "يمين",
    },
    he: Strings {
        name: "אוזניות אלחוטיות",
        price: "99.99 $",
        left: "שמאל",
        top: "למעלה",
        bottom: "למטה",
        right: "ימין",
    },
};

#[component]
pub fn HoverCardRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();
    let sides = [
        (HoverCardSide::Left, "left", t.left),
        (HoverCardSide::Top, "top", t.top),
        (HoverCardSide::Bottom, "bottom", t.bottom),
        (HoverCardSide::Right, "right", t.right),
    ];

    rsx! {
        div {
            class: "flex flex-wrap justify-center gap-2",
            for (side, key, label) in sides {
                HoverCard {
                    key: "{key}",
                    open_delay: 10,
                    close_delay: 100,
                    HoverCardTrigger {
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
                    HoverCardContent {
                        side: side,
                        class: "flex w-64 flex-col gap-1",
                        "dir": dir_str,
                        div { class: "font-semibold", "{t.name}" }
                        div { class: "text-sm text-muted-foreground", "{t.price}" }
                    }
                }
            }
        }
    }
}
