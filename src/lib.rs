#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

pub mod button;

pub use button::*;
pub use shadcn_dioxus_registry::{
    SHADCN_BASE_CSS, cn, cn2, icons, merge_classes, styles, utils,
};
