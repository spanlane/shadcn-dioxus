use dioxus::prelude::*;
use shadcn_dioxus::{
    ResizableHandle, ResizableOrientation, ResizablePanel, ResizablePanelGroup,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct ResizableCopy {
    one: &'static str,
    two: &'static str,
    three: &'static str,
}

const TRANSLATIONS: Translations<ResizableCopy> = Translations {
    en: ResizableCopy {
        one: "One",
        two: "Two",
        three: "Three",
    },
    ar: ResizableCopy {
        one: "واحد",
        two: "اثنان",
        three: "ثلاثة",
    },
    he: ResizableCopy {
        one: "אחד",
        two: "שניים",
        three: "שלושה",
    },
};

#[component]
pub fn ResizableRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir();
    let dir_str = lang.dir_str();

    rsx! {
        ResizablePanelGroup {
            orientation: ResizableOrientation::Horizontal,
            direction: Some(dir),
            class: "max-w-sm rounded-lg border",
            "dir": dir_str,
            ResizablePanel { default_size: 50.0,
                div { class: "flex h-[200px] items-center justify-center p-6",
                    span { class: "font-semibold", "{t.one}" }
                }
            }
            ResizableHandle { with_handle: true }
            ResizablePanel { default_size: 50.0,
                ResizablePanelGroup {
                    orientation: ResizableOrientation::Vertical,
                    direction: Some(dir),
                    "dir": dir_str,
                    ResizablePanel { default_size: 25.0,
                        div { class: "flex h-full items-center justify-center p-6",
                            span { class: "font-semibold", "{t.two}" }
                        }
                    }
                    ResizableHandle { with_handle: true }
                    ResizablePanel { default_size: 75.0,
                        div { class: "flex h-full items-center justify-center p-6",
                            span { class: "font-semibold", "{t.three}" }
                        }
                    }
                }
            }
        }
    }
}
