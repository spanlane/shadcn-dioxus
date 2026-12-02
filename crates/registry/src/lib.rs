#![forbid(unsafe_code)]

pub mod blocks;
pub mod hooks;
pub mod icons;
pub mod styles;
pub mod ui;
pub mod utils;

pub use hooks::*;
pub use styles::SHADCN_BASE_CSS;
pub use ui::*;
pub use utils::{cn, cn2, merge_classes};
