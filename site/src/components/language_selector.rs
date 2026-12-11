use dioxus::prelude::*;
use shadcn_dioxus::{
    Direction, Select, SelectContent, SelectGroup, SelectItem, SelectItemData, SelectTrigger,
    SelectTriggerSize, SelectValue, cn,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Language {
    En,
    Ar,
    He,
}

impl Language {
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ar => "ar",
            Self::He => "he",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Ar => "Arabic (العربية)",
            Self::He => "Hebrew (עברית)",
        }
    }

    pub const fn dir(self) -> Direction {
        match self {
            Self::En => Direction::Ltr,
            Self::Ar | Self::He => Direction::Rtl,
        }
    }

    pub const fn dir_str(self) -> &'static str {
        match self {
            Self::En => "ltr",
            Self::Ar | Self::He => "rtl",
        }
    }

    pub const fn locale(self) -> &'static str {
        match self {
            Self::En => "en-US",
            Self::Ar => "ar-SA",
            Self::He => "he-IL",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" => Some(Self::En),
            "ar" => Some(Self::Ar),
            "he" => Some(Self::He),
            _ => None,
        }
    }
}

pub const LANGUAGE_OPTIONS: &[(Language, &str)] = &[
    (Language::En, "English"),
    (Language::Ar, "Arabic (العربية)"),
    (Language::He, "Hebrew (עברית)"),
];

/// Static three-language translation bundle (`en` / `ar` / `he`) for RTL docs previews.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Translations<T> {
    pub en: T,
    pub ar: T,
    pub he: T,
}

impl<T> Translations<T> {
    pub const fn get(&self, lang: Language) -> &T {
        match lang {
            Language::En => &self.en,
            Language::Ar => &self.ar,
            Language::He => &self.he,
        }
    }
}

#[derive(Clone, Copy)]
pub struct LanguageContext {
    pub language: Signal<Language>,
}

impl LanguageContext {
    pub fn get(&self) -> Language {
        (self.language)()
    }

    pub fn set(&mut self, next: Language) {
        self.language.set(next);
    }

    pub fn dir(&self) -> Direction {
        self.get().dir()
    }

    pub fn dir_str(&self) -> &'static str {
        self.get().dir_str()
    }

    pub fn locale(&self) -> &'static str {
        self.get().locale()
    }
}

#[component]
pub fn LanguageProvider(
    #[props(default = Language::Ar)] default_language: Language,
    children: Element,
) -> Element {
    let language = use_signal(|| default_language);
    use_context_provider(|| LanguageContext { language });
    children
}

pub fn use_language_context() -> Option<LanguageContext> {
    try_use_context::<LanguageContext>()
}

/// Returns the active language from the nearest [`LanguageProvider`], or `default_language`
/// when rendered outside a provider.
pub fn use_current_language(default_language: Language) -> Language {
    use_language_context()
        .map(|ctx| ctx.get())
        .unwrap_or(default_language)
}

#[component]
pub fn LanguageSelector(
    value: Language,
    on_value_change: EventHandler<Language>,
    #[props(default, into)] class: Option<String>,
    #[props(default = vec![Language::En, Language::Ar, Language::He])] languages: Vec<Language>,
) -> Element {
    let visible_options: Vec<(Language, &'static str)> = LANGUAGE_OPTIONS
        .iter()
        .copied()
        .filter(|(lang, _)| languages.contains(lang))
        .collect();

    let items: Vec<SelectItemData> = visible_options
        .iter()
        .map(|(lang, label)| SelectItemData::new(lang.code(), *label, false))
        .collect();

    let trigger_class = cn(["w-36", class.as_deref().unwrap_or("")]);

    rsx! {
        Select {
            items: Some(items),
            value: Some(value.code().to_string()),
            dir: Some(Direction::Ltr),
            on_value_change: move |next: Option<String>| {
                if let Some(code) = next.as_deref() {
                    if let Some(lang) = Language::from_code(code) {
                        on_value_change.call(lang);
                    }
                }
            },
            SelectTrigger {
                size: SelectTriggerSize::Sm,
                class: trigger_class,
                "dir": "ltr",
                "data-name": "language-selector",
                SelectValue {}
            }
            SelectContent {
                class: "data-open:animate-none data-closed:animate-none",
                "dir": "ltr",
                SelectGroup {
                    for (lang, label) in visible_options {
                        SelectItem {
                            key: "{lang.code()}",
                            value: lang.code(),
                            "{label}"
                        }
                    }
                }
            }
        }
    }
}
