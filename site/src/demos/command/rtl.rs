use dioxus::prelude::*;
use dioxus_icons::lucide::{Calculator, Calendar, CreditCard, Settings, Smile, User};
use shadcn_dioxus::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList, CommandSeparator,
    CommandShortcut,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct CommandCopy {
    placeholder: &'static str,
    empty: &'static str,
    suggestions: &'static str,
    calendar: &'static str,
    search_emoji: &'static str,
    calculator: &'static str,
    settings: &'static str,
    profile: &'static str,
    billing: &'static str,
}

const TRANSLATIONS: Translations<CommandCopy> = Translations {
    en: CommandCopy {
        placeholder: "Type a command or search...",
        empty: "No results found.",
        suggestions: "Suggestions",
        calendar: "Calendar",
        search_emoji: "Search Emoji",
        calculator: "Calculator",
        settings: "Settings",
        profile: "Profile",
        billing: "Billing",
    },
    ar: CommandCopy {
        placeholder: "اكتب أمرًا أو ابحث...",
        empty: "لم يتم العثور على نتائج.",
        suggestions: "اقتراحات",
        calendar: "التقويم",
        search_emoji: "البحث عن الرموز التعبيرية",
        calculator: "الآلة الحاسبة",
        settings: "الإعدادات",
        profile: "الملف الشخصي",
        billing: "الفوترة",
    },
    he: CommandCopy {
        placeholder: "הקלד פקודה או חפש...",
        empty: "לא נמצאו תוצאות.",
        suggestions: "הצעות",
        calendar: "לוח שנה",
        search_emoji: "חפש אמוג'י",
        calculator: "מחשבון",
        settings: "הגדרות",
        profile: "פרופיל",
        billing: "חיוב",
    },
};

#[component]
pub fn CommandRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir_str();

    rsx! {
        Command {
            label: t.suggestions,
            class: "max-w-sm rounded-lg border",
            dir: dir,
            CommandInput {
                placeholder: t.placeholder,
                dir: dir,
            }
            CommandList {
                CommandEmpty { "{t.empty}" }
                CommandGroup {
                    heading: t.suggestions,
                    CommandItem {
                        value: t.calendar,
                        Calendar { class: "size-4", "aria-hidden": "true" }
                        span { "{t.calendar}" }
                    }
                    CommandItem {
                        value: t.search_emoji,
                        Smile { class: "size-4", "aria-hidden": "true" }
                        span { "{t.search_emoji}" }
                    }
                    CommandItem {
                        value: t.calculator,
                        disabled: true,
                        Calculator { class: "size-4", "aria-hidden": "true" }
                        span { "{t.calculator}" }
                    }
                }
                CommandSeparator {}
                CommandGroup {
                    heading: t.settings,
                    CommandItem {
                        value: t.profile,
                        User { class: "size-4", "aria-hidden": "true" }
                        span { "{t.profile}" }
                        CommandShortcut { "⌘P" }
                    }
                    CommandItem {
                        value: t.billing,
                        CreditCard { class: "size-4", "aria-hidden": "true" }
                        span { "{t.billing}" }
                        CommandShortcut { "⌘B" }
                    }
                    CommandItem {
                        value: t.settings,
                        Settings { class: "size-4", "aria-hidden": "true" }
                        span { "{t.settings}" }
                        CommandShortcut { "⌘S" }
                    }
                }
            }
        }
    }
}
