pub mod blocks;
#[cfg(feature = "demo-data")]
pub mod charts;
pub mod colors;
pub mod components_index;
pub mod create;
pub mod doc_page;
pub mod examples;
pub mod home;
pub mod not_found;
pub mod preview;
pub mod typeset;
pub mod view;

pub use blocks::{BlocksCategory, BlocksIndex};
#[cfg(feature = "demo-data")]
pub use charts::{ChartsCategory, ChartsIndex};
#[cfg(not(feature = "demo-data"))]
mod charts_disabled {
    use dioxus::prelude::*;

    #[component]
    pub fn ChartsIndex() -> Element {
        rsx! {
            div {
                class: "text-sm text-muted-foreground p-6",
                "Charts page disabled in current feature build (enable `demo-data`)."
            }
        }
    }

    #[component]
    pub fn ChartsCategory(chart_type: String) -> Element {
        let _ = chart_type;
        rsx! {
            div {
                class: "text-sm text-muted-foreground p-6",
                "Charts category page disabled in current feature build (enable `demo-data`)."
            }
        }
    }
}
#[cfg(not(feature = "demo-data"))]
pub use charts_disabled::{ChartsCategory, ChartsIndex};
pub use colors::Colors;
pub use components_index::ComponentsIndex;
pub use create::Create;
pub use doc_page::{DocPageView, DocsIndex};
pub use examples::{ExamplePage, ExamplesIndex};
pub use home::Home;
pub use not_found::NotFound;
pub use preview::Preview;
pub use typeset::Typeset;
pub use view::View;
