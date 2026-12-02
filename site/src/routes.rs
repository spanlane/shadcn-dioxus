use dioxus::prelude::*;

use crate::components::DocsLayout;
use crate::pages::{
    Colors, ComponentsIndex, Create, DocPageView, DocsIndex, Home, NotFound, Preview,
};

#[derive(Routable, Clone, PartialEq, Debug)]
pub enum Route {
    #[route("/")]
    Home {},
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
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}
