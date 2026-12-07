use dioxus::prelude::*;
use shadcn_dioxus::{
    Label, Select, SelectAlign, SelectContent, SelectGroup, SelectItem, SelectItemData,
    SelectPosition, SelectTrigger, SelectTriggerSize, SelectValue, cn,
};
use shadcn_dioxus_schema::all_themes;

use crate::components::active_theme::use_active_theme;

/// Theme selector dropdown bound to [`crate::components::active_theme::ActiveThemeContext`].
#[component]
pub fn ThemeSelector(#[props(default, into)] class: Option<String>) -> Element {
    let mut active_theme = use_active_theme();
    let current = active_theme.current();

    let mut themes: Vec<_> = all_themes().iter().collect();
    themes.sort_by(|a, b| a.title.cmp(b.title));

    let items: Vec<SelectItemData> = themes
        .iter()
        .map(|t| SelectItemData::new(t.name, t.title, false))
        .collect();

    let current_title = themes
        .iter()
        .find(|t| t.name == current)
        .map(|t| t.title)
        .unwrap_or("Neutral");

    let wrapper_class = cn(["flex items-center gap-2", class.as_deref().unwrap_or("")]);

    rsx! {
        div {
            class: "{wrapper_class}",
            Label {
                r#for: "theme-selector",
                class: "sr-only",
                "Theme"
            }
            Select {
                value: Some(current.clone()),
                items: Some(items),
                on_value_change: move |next: Option<String>| {
                    if let Some(theme) = next {
                        active_theme.set(theme);
                    }
                },
                SelectTrigger {
                    id: "theme-selector",
                    size: SelectTriggerSize::Sm,
                    class: "justify-start border-secondary bg-secondary text-secondary-foreground shadow-none",
                    SelectValue {
                        placeholder: "Theme",
                        "Theme: {current_title}"
                    }
                }
                SelectContent {
                    align: SelectAlign::End,
                    position: SelectPosition::Popper,
                    class: "max-h-80",
                    SelectGroup {
                        for t in themes {
                            SelectItem {
                                key: "{t.name}",
                                value: t.name,
                                text: t.title,
                                class: "data-selected:opacity-50",
                                "{t.title}"
                            }
                        }
                    }
                }
            }
        }
    }
}
