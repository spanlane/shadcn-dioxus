use dioxus::prelude::*;
use dioxus_icons::lucide::ArrowRight;
use shadcn_dioxus::{
    Button, ButtonGroup, ButtonSize, ButtonVariant, Input, Select, SelectContent, SelectGroup,
    SelectItem, SelectItemData, SelectTrigger,
};

const CURRENCIES: &[(&str, &str)] = &[
    ("$", "US Dollar"),
    ("€", "Euro"),
    ("£", "British Pound"),
];

#[component]
pub fn ButtonGroupSelect() -> Element {
    let mut currency = use_signal(|| "$".to_string());
    let items: Vec<SelectItemData> = CURRENCIES
        .iter()
        .map(|(sym, label)| SelectItemData::new(*sym, format!("{sym} {label}"), false))
        .collect();

    rsx! {
        ButtonGroup { nested: true,
            ButtonGroup {
                Select {
                    items: Some(items),
                    value: currency(),
                    on_value_change: move |next: Option<String>| {
                        if let Some(val) = next {
                            currency.set(val);
                        }
                    },
                    SelectTrigger { class: "font-mono", "{currency}" }
                    SelectContent { class: "min-w-28",
                        SelectGroup {
                            for (sym, label) in CURRENCIES {
                                SelectItem { key: "{sym}", value: *sym,
                                    "{sym} "
                                    span { class: "text-muted-foreground", "{label}" }
                                }
                            }
                        }
                    }
                }
                Input { placeholder: "10.00", pattern: "[0-9]*" }
            }
            ButtonGroup {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    "aria-label": "Send",
                    ArrowRight { class: "cn-rtl-flip", "aria-hidden": "true" }
                }
            }
        }
    }
}
