use dioxus::prelude::*;

use crate::components::{DocsLayout, SiteShellLayout};
use crate::pages::{
    BlocksCategory, BlocksIndex, ChartsCategory, ChartsIndex, Colors, ComponentsIndex, Create,
    DocPageView, DocsIndex, ExamplePage, ExamplesIndex, Home, NotFound, Preview, Typeset, View,
};

#[derive(Routable, Clone, PartialEq, Debug)]
pub enum Route {
    #[route("/")]
    Home {},
    #[layout(SiteShellLayout)]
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
        #[route("/typeset")]
        Typeset {},
    #[end_layout]
    #[layout(DocsLayout)]
        #[route("/colors")]
        Colors {},
        #[route("/create")]
        Create {},
        #[route("/docs")]
        DocsIndex {},
        #[route("/docs/components")]
        ComponentsIndex {},
        #[route("/docs/:..slug")]
        DocPageView { slug: Vec<String> },
    #[end_layout]
    #[route("/preview/:name")]
    Preview { name: String },
    #[route("/view/:style/:name")]
    View { style: String, name: String },
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}
