use dioxus::prelude::*;

use crate::components::DocsLayout;
use crate::pages::{ComponentsIndex, DocPageView, DocsIndex, Home, NotFound};

#[derive(Routable, Clone, PartialEq, Debug)]
pub enum Route {
    #[route("/")]
    Home {},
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
