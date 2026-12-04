use dioxus::prelude::*;

use crate::components::{AppLayout, DocsLayout};
use crate::pages::{
    BlocksCategory, BlocksIndex, ChartsCategory, ChartsIndex, Colors, ComponentsIndex, Create,
    DocPageView, DocsIndex, ExamplePage, ExamplesIndex, Home, NotFound, Preview, Typeset, View,
};

#[derive(Routable, Clone, PartialEq, Debug)]
pub enum Route {
    #[route("/preview/:name")]
    Preview { name: String },
    #[route("/view/:style/:name")]
    View { style: String, name: String },
    #[layout(AppLayout)]
        #[route("/")]
        Home {},
        #[route("/blocks")]
        BlocksIndex {},
        #[route("/blocks/:category")]
        BlocksCategory { category: String },
        #[route("/charts")]
        ChartsIndex {},
        #[route("/charts/:chart_type")]
        ChartsCategory { chart_type: String },
        #[route("/examples")]
        ExamplesIndex {},
        #[route("/examples/:slug")]
        ExamplePage { slug: String },
        #[route("/colors")]
        Colors {},
        #[route("/create")]
        Create {},
        #[route("/typeset")]
        Typeset {},
        #[layout(DocsLayout)]
            #[route("/docs")]
            DocsIndex {},
            #[route("/docs/components")]
            ComponentsIndex {},
            #[route("/docs/:..slug")]
            DocPageView { slug: Vec<String> },
        #[end_layout]
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::Route;

    #[test]
    fn preview_and_view_routes_take_precedence_over_not_found() {
        assert_eq!(
            Route::from_str("/preview/button-demo").unwrap(),
            Route::Preview {
                name: "button-demo".to_string(),
            }
        );
        assert_eq!(
            Route::from_str("/view/nova/button-demo").unwrap(),
            Route::View {
                style: "nova".to_string(),
                name: "button-demo".to_string(),
            }
        );
        assert_eq!(
            Route::from_str("/nonexistent-route-404").unwrap(),
            Route::NotFound {
                segments: vec!["nonexistent-route-404".to_string()],
            }
        );
    }
}
