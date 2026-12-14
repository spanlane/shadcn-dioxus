#![forbid(unsafe_code)]

//! Pure Rust AST source transforms and 8-style `.cn-*` style compiler shared by
//! `xtask` and `site/build.rs`.

pub mod cfg_strip;
pub mod imports;
pub mod style_compiler;

pub use self::cfg_strip::{has_cfg_test_attr, strip_cfg_test_items};
pub use self::imports::{
    ExtractedRustSource, extract_and_rewrite_rust_source, rewrite_registry_imports,
};
pub use self::style_compiler::{
    ALLOWLISTED_CN_MARKERS, DEFAULT_MENU_MARKERS, STYLES, StyleAuditReport, StyleMap,
    audit_style_css, expand_rust_source, load_style_map, parse_style_css,
    strip_default_menu_markers, strip_manual_cn_markers, verify_no_leaked_cn_tokens,
};
