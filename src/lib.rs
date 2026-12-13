#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

pub use shadcn_dioxus_registry::{
    SHADCN_BASE_CSS, cn, cn2, hooks, icons, merge_classes, styles, ui, utils,
};
pub use shadcn_dioxus_registry::hooks::*;
#[allow(unused_imports)]
pub use shadcn_dioxus_registry::ui::*;
