use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use shadcn_dioxus_schema::{
    ComponentsJson, MenuAccent, MenuColor, decode_preset, is_safe_target,
};

use crate::SHADCN_BASE_CSS;
use crate::cli::{AddArgs, InitArgs, InitTemplate};
use crate::commands::add;
use crate::commands::resolve_cwd;
use crate::config::{COMPONENTS_JSON_FILENAME, ResolvedPaths, save_config};
use crate::updaters::{ensure_mod_declarations, update_cargo_dependencies};

const DEFAULT_UTILS_RS: &str = r#"/// Merges Tailwind CSS classes, resolving conflicts via `tw_merge`.
pub fn cn(classes: &[&str]) -> String {
    tw_merge::merge::tw_merge_slice(classes)
}
"#;

/// Executes `shadcn-dioxus init` (alias `create`).
pub fn run(args: InitArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let cfg_path = cwd.join(COMPONENTS_JSON_FILENAME);

    if cfg_path.exists() {
        if args.force {
            let backup_path = cwd.join(format!("{COMPONENTS_JSON_FILENAME}.bak"));
            fs::copy(&cfg_path, &backup_path).with_context(|| {
                format!(
                    "failed to back up existing {} to {}",
                    cfg_path.display(),
                    backup_path.display()
                )
            })?;
        } else {
            bail!(
                "{COMPONENTS_JSON_FILENAME} already exists at {}. Pass --force to overwrite.",
                cfg_path.display()
            );
        }
    }

    let mut config = ComponentsJson {
        style: args.style.clone(),
        rtl: args.rtl,
        ..Default::default()
    };
    config.tailwind.base_color = args.base_color.clone();
    config.tailwind.css = args.css.clone();
    config.tailwind.css_variables = !args.no_css_variables;

    if let Some(alias) = &args.components_alias {
        config.aliases.components = alias.clone();
    }
    if let Some(alias) = &args.utils_alias {
        config.aliases.utils = alias.clone();
    }
    if let Some(alias) = &args.ui_alias {
        config.aliases.ui = Some(alias.clone());
    }
    if let Some(alias) = &args.hooks_alias {
        config.aliases.hooks = Some(alias.clone());
    }
    if let Some(alias) = &args.lib_alias {
        config.aliases.lib = Some(alias.clone());
    }

    if let Some(code) = &args.preset {
        let preset = decode_preset(code)
            .ok_or_else(|| anyhow::anyhow!("invalid preset code `{code}`"))?;
        config.style = preset.style;
        config.tailwind.base_color = preset.base_color;
        config.icon_library = Some(preset.icon_library);
        config.menu_color = parse_menu_color(&preset.menu_color);
        config.menu_accent = parse_menu_accent(&preset.menu_accent);
    }

    let paths = ResolvedPaths::from_config(&cwd, &config);
    let cwd_str = cwd.to_string_lossy();
    if !is_safe_target(&config.tailwind.css, &cwd_str)
        || !is_safe_target(&paths.tailwind_css.to_string_lossy(), &cwd_str)
    {
        bail!(
            "refusing to write CSS outside project root: `{}`",
            config.tailwind.css
        );
    }
    if !is_safe_target(&paths.utils.to_string_lossy(), &cwd_str) {
        bail!(
            "refusing to write utils outside project root: `{}`",
            paths.utils.display()
        );
    }

    let saved_cfg_path = save_config(&cwd, &config)?;

    // Write base Tailwind v4 stylesheet if missing or forced.
    if !paths.tailwind_css.exists() || args.force {
        if let Some(parent) = paths.tailwind_css.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!("failed to create CSS directory {}", parent.display())
            })?;
        }
        fs::write(&paths.tailwind_css, SHADCN_BASE_CSS).with_context(|| {
            format!("failed to write base CSS to {}", paths.tailwind_css.display())
        })?;
    }

    if let Some(template) = args.template {
        scaffold_template(&cwd, &paths, &config, template, args.force)?;
    }

    let has_registry_source = args.registry.is_some()
        || std::env::var("SHADCN_REGISTRY_URL")
            .ok()
            .is_some_and(|v| !v.trim().is_empty());

    if has_registry_source || !args.components.is_empty() {
        let mut to_install = Vec::with_capacity(1 + args.components.len());
        if !args.components.iter().any(|c| c == "utils") {
            to_install.push("utils".to_string());
        }
        to_install.extend(args.components.clone());

        let add_args = AddArgs {
            components: to_install,
            yes: args.yes || args.defaults,
            overwrite: args.force,
            cwd: Some(cwd.clone()),
            all: false,
            path: None,
            silent: args.silent,
            dry_run: false,
            diff: None,
            view: None,
            no_deps_install: args.no_deps_install,
            skip_preflight: args.skip_preflight,
            proxy: args.proxy.clone(),
            registry: args.registry.clone(),
        };
        add::run(add_args)?;
    } else {
        // Offline scaffold when no registry override or components were requested.
        if !paths.utils.exists() || args.force {
            if let Some(parent) = paths.utils.parent() {
                fs::create_dir_all(parent).with_context(|| {
                    format!("failed to create utils directory {}", parent.display())
                })?;
            }
            fs::write(&paths.utils, DEFAULT_UTILS_RS).with_context(|| {
                format!("failed to scaffold utils at {}", paths.utils.display())
            })?;
        }
        ensure_mod_declarations(&cwd, &paths.src_root, &paths.utils, false)?;

        let cargo_toml = cwd.join("Cargo.toml");
        if cargo_toml.exists() {
            update_cargo_dependencies(
                &cargo_toml,
                &["tw_merge@0.1".to_string()],
                &[],
                args.no_deps_install,
                false,
            )?;
        }
    }

    if !args.silent {
        println!("Initialized shadcn-dioxus in {}", cwd.display());
        println!("  config: {}", saved_cfg_path.display());
        println!("  css:    {}", paths.tailwind_css.display());
    }

    Ok(())
}

pub(crate) fn parse_menu_color(raw: &str) -> MenuColor {
    match raw {
        "inverted" => MenuColor::Inverted,
        "default-translucent" => MenuColor::DefaultTranslucent,
        "inverted-translucent" => MenuColor::InvertedTranslucent,
        _ => MenuColor::Default,
    }
}

pub(crate) fn parse_menu_accent(raw: &str) -> MenuAccent {
    match raw {
        "bold" => MenuAccent::Bold,
        _ => MenuAccent::Subtle,
    }
}

fn scaffold_template(
    cwd: &Path,
    paths: &ResolvedPaths,
    config: &ComponentsJson,
    template: InitTemplate,
    force: bool,
) -> Result<()> {
    let cwd_str = cwd.to_string_lossy();
    let pkg_name = derive_package_name(cwd);

    let cargo_toml_path = cwd.join("Cargo.toml");
    let dioxus_toml_path = cwd.join("Dioxus.toml");
    let main_rs_path = paths.src_root.join("main.rs");
    let components_mod_path = paths.components.join("mod.rs");

    for path in [
        &cargo_toml_path,
        &dioxus_toml_path,
        &main_rs_path,
        &components_mod_path,
    ] {
        if !is_safe_target(&path.to_string_lossy(), &cwd_str) {
            bail!(
                "refusing to scaffold template file outside project root: `{}`",
                path.display()
            );
        }
    }

    let cargo_toml_content = render_template_cargo_toml(&pkg_name, template);
    let dioxus_toml_content = render_template_dioxus_toml(&pkg_name, &config.tailwind.css);
    let main_rs_content = render_template_main_rs(&pkg_name, template);

    for (path, content) in [
        (&cargo_toml_path, cargo_toml_content),
        (&dioxus_toml_path, dioxus_toml_content),
        (&main_rs_path, main_rs_content),
    ] {
        if !path.exists() || force {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).with_context(|| {
                    format!("failed to create directory {}", parent.display())
                })?;
            }
            fs::write(path, content)
                .with_context(|| format!("failed to write template file {}", path.display()))?;
        }
    }

    if !components_mod_path.exists() {
        if let Some(parent) = components_mod_path.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!("failed to create directory {}", parent.display())
            })?;
        }
        fs::write(&components_mod_path, "// Component modules.\n").with_context(|| {
            format!(
                "failed to write components module {}",
                components_mod_path.display()
            )
        })?;
    }

    Ok(())
}

fn derive_package_name(cwd: &Path) -> String {
    let raw = cwd
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("shadcn-dioxus-app");

    let mut slug = String::with_capacity(raw.len());
    let mut prev_dash = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() {
        "shadcn-dioxus-app".to_string()
    } else if slug.as_bytes()[0].is_ascii_digit() {
        format!("app-{slug}")
    } else {
        slug
    }
}

fn render_template_cargo_toml(pkg_name: &str, template: InitTemplate) -> String {
    match template {
        InitTemplate::Web => format!(
            r#"[package]
name = "{pkg_name}"
version = "0.1.0"
edition = "2024"

[dependencies]
dioxus = "0.8.0-alpha.4"
tw_merge = "0.1"
monoxus = "0.4.2"

[features]
default = ["web"]
web = ["dioxus/web"]
"#
        ),
        InitTemplate::Fullstack => format!(
            r#"[package]
name = "{pkg_name}"
version = "0.1.0"
edition = "2024"

[dependencies]
dioxus = {{ version = "0.8.0-alpha.4", features = ["fullstack"] }}
tw_merge = "0.1"
monoxus = "0.4.2"

[features]
default = ["web"]
web = ["dioxus/web"]
server = ["dioxus/server"]
"#
        ),
        InitTemplate::Native => format!(
            r#"[package]
name = "{pkg_name}"
version = "0.1.0"
edition = "2024"

[dependencies]
dioxus = "0.8.0-alpha.4"
tw_merge = "0.1"
monoxus = "0.4.2"
oxidase = "0.4.15"

[features]
default = ["native"]
native = ["dioxus/native", "monoxus/native", "oxidase/native"]

[patch.crates-io]
blitz-shell = {{ git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }}
blitz-dom = {{ git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }}
blitz-traits = {{ git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }}
blitz-paint = {{ git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }}
dioxus-native = {{ git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }}
dioxus-native-dom = {{ git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }}
stylo = {{ git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }}
stylo_traits = {{ git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }}
stylo_atoms = {{ git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }}
stylo_static_prefs = {{ git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }}
stylo_dom = {{ git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }}
selectors = {{ git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }}
servo_arc = {{ git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }}
stylo_malloc_size_of = {{ git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }}
to_shmem = {{ git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }}
to_shmem_derive = {{ git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }}
stylo_derive = {{ git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }}
"#
        ),
    }
}

fn render_template_dioxus_toml(pkg_name: &str, tailwind_css: &str) -> String {
    format!(
        r#"[application]
name = "{pkg_name}"
asset_dir = "assets"
tailwind_input = "{tailwind_css}"
tailwind_output = "assets/tailwind.css"

[web.app]
title = "{pkg_name}"
"#
    )
}

fn render_template_main_rs(pkg_name: &str, template: InitTemplate) -> String {
    match template {
        InitTemplate::Web => format!(
            r#"mod components;
mod lib;

use dioxus::prelude::*;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {{
    dioxus::launch(App);
}}

#[component]
fn App() -> Element {{
    rsx! {{
        document::Link {{ rel: "stylesheet", href: TAILWIND_CSS }}
        main {{ class: "min-h-screen bg-background text-foreground p-8",
            h1 {{ class: "text-2xl font-bold", "{pkg_name}" }}
        }}
    }}
}}
"#
        ),
        InitTemplate::Native => format!(
            r#"mod components;
mod lib;

use dioxus::prelude::*;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[oxidase::main]
fn main() {{
    dioxus::launch(App);
}}

#[component]
fn App() -> Element {{
    rsx! {{
        document::Link {{ rel: "stylesheet", href: TAILWIND_CSS }}
        main {{ class: "min-h-screen bg-background text-foreground p-8",
            h1 {{ class: "text-2xl font-bold", "{pkg_name}" }}
        }}
    }}
}}
"#
        ),
        InitTemplate::Fullstack => format!(
            r#"mod components;
mod lib;

use dioxus::prelude::*;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {{
    dioxus::launch(App);
}}

#[component]
fn App() -> Element {{
    let mut greeting = use_signal(String::new);

    rsx! {{
        document::Link {{ rel: "stylesheet", href: TAILWIND_CSS }}
        main {{ class: "min-h-screen bg-background text-foreground p-8 space-y-4",
            h1 {{ class: "text-2xl font-bold", "{pkg_name}" }}
            button {{
                class: "rounded-md bg-primary px-4 py-2 text-primary-foreground",
                onclick: move |_| async move {{
                    if let Ok(msg) = echo_server("hello".to_string()).await {{
                        greeting.set(msg);
                    }}
                }},
                "Call Server"
            }}
            if !greeting().is_empty() {{
                p {{ "{{greeting}}" }}
            }}
        }}
    }}
}}

#[server]
async fn echo_server(input: String) -> Result<String, ServerFnError> {{
    Ok(format!("server: {{input}}"))
}}
"#
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_template_omits_native_bootstrap_and_uses_monoxus_0_4_1() {
        let cargo_toml = render_template_cargo_toml("my-web-app", InitTemplate::Web);
        let main_rs = render_template_main_rs("my-web-app", InitTemplate::Web);

        assert!(cargo_toml.contains(r#"monoxus = "0.4.2""#));
        assert!(!cargo_toml.contains("oxidase"));
        assert!(!cargo_toml.contains("[patch.crates-io]"));
        assert!(!main_rs.contains("#[oxidase::main]"));
        assert!(main_rs.contains("fn main() {\n    dioxus::launch(App);\n}"));
    }

    #[test]
    fn fullstack_template_uses_monoxus_0_4_1_without_native_bootstrap() {
        let cargo_toml = render_template_cargo_toml("my-fs-app", InitTemplate::Fullstack);
        let main_rs = render_template_main_rs("my-fs-app", InitTemplate::Fullstack);

        assert!(cargo_toml.contains(r#"monoxus = "0.4.2""#));
        assert!(!cargo_toml.contains("oxidase"));
        assert!(!cargo_toml.contains("[patch.crates-io]"));
        assert!(!main_rs.contains("#[oxidase::main]"));
    }

    #[test]
    fn native_template_includes_oxidase_main_patches_and_monoxus_0_4_1() {
        let cargo_toml = render_template_cargo_toml("my-native-app", InitTemplate::Native);
        let main_rs = render_template_main_rs("my-native-app", InitTemplate::Native);

        assert!(cargo_toml.contains(r#"monoxus = "0.4.2""#));
        assert!(cargo_toml.contains(r#"oxidase = "0.4.15""#));
        assert!(
            cargo_toml.contains(r#"native = ["dioxus/native", "monoxus/native", "oxidase/native"]"#)
        );
        assert!(cargo_toml.contains("[patch.crates-io]"));
        assert_eq!(cargo_toml.matches("spanlane-main-v0.3.14").count(), 6);
        assert_eq!(
            cargo_toml.matches("spanlane-stylo-v0.25.0-dogfood.1").count(),
            11
        );
        assert!(main_rs.contains("#[oxidase::main]\nfn main() {\n    dioxus::launch(App);\n}"));
    }
}
