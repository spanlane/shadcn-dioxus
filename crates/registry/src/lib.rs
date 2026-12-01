#![forbid(unsafe_code)]

pub mod icons;
pub mod styles;
pub mod utils;

pub use styles::SHADCN_BASE_CSS;
pub use utils::{cn, cn2, merge_classes};
