use dioxus::prelude::*;
use shadcn_dioxus::{
    BarChart, ChartConfig, ChartContainer, ChartDatum, ChartLegend, ChartLegendContent,
    ChartTooltip, ChartTooltipContent, Direction,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    months: [&'static str; 6],
    desktop: &'static str,
    mobile: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        months: ["January", "February", "March", "April", "May", "June"],
        desktop: "Desktop",
        mobile: "Mobile",
    },
    ar: Strings {
        months: ["يناير", "فبراير", "مارس", "أبريل", "مايو", "يونيو"],
        desktop: "سطح المكتب",
        mobile: "الجوال",
    },
    he: Strings {
        months: ["ינואר", "פברואר", "מרץ", "אפריל", "מאי", "יוני"],
        desktop: "מחשב",
        mobile: "נייד",
    },
};

const SERIES_VALUES: &[(f64, f64)] = &[
    (186.0, 80.0),
    (305.0, 200.0),
    (237.0, 120.0),
    (73.0, 190.0),
    (209.0, 130.0),
    (214.0, 140.0),
];

fn short_label(s: &str) -> String {
    s.chars().take(3).collect()
}

#[component]
pub fn ChartRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let is_rtl = lang.dir() == Direction::Rtl;

    let config = ChartConfig::new()
        .with_series("desktop", t.desktop, "var(--chart-2)")
        .with_series("mobile", t.mobile, "var(--chart-1)");

    let data: Vec<ChartDatum> = t
        .months
        .iter()
        .zip(SERIES_VALUES.iter())
        .map(|(month, (desktop, mobile))| {
            ChartDatum::new(short_label(month))
                .with_value("desktop", *desktop)
                .with_value("mobile", *mobile)
        })
        .collect();

    let month_pairs: Vec<(String, &'static str)> = t
        .months
        .iter()
        .map(|full| (short_label(full), *full))
        .collect();

    rsx! {
        ChartContainer {
            config: config,
            data: data.clone(),
            class: "min-h-[200px] w-full",
            BarChart {
                data: data,
                reversed: is_rtl,
                show_grid: true,
                show_x_axis: true,
                show_y_axis: false,
            }
            ChartTooltip {
                ChartTooltipContent {
                    label_class: "w-32",
                    label_formatter: Callback::new(move |(label, _): (String, ChartDatum)| {
                        month_pairs
                            .iter()
                            .find(|(short, _)| short == &label)
                            .map(|(_, full)| (*full).to_owned())
                            .unwrap_or(label)
                    }),
                }
            }
            ChartLegend {
                ChartLegendContent {}
            }
        }
    }
}
