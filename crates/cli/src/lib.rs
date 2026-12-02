#![forbid(unsafe_code)]

pub const SHADCN_BASE_CSS: &str = include_str!("../../registry/assets/shadcn.css");
pub const DEFAULT_REGISTRY_URL: &str = "https://shadcn-dioxus.com/r";

pub mod cli;
pub mod commands;
pub mod config;
pub mod fetcher;
pub mod mcp;
pub mod resolver;
pub mod transform_icons;
pub mod transform_rtl;
pub mod transformers;
pub mod updaters;
