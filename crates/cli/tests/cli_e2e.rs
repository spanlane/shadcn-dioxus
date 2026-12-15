#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use shadcn_dioxus_cli::transformers::TRANSLUCENT_CLASSES;
use shadcn_dioxus_schema::urls::{
    DEFAULT_SITE_ORIGIN, REGISTRY_ITEM_SCHEMA_URL, REGISTRY_SCHEMA_URL,
};
use shadcn_dioxus_schema::{
    CargoDependency, ComponentsJson, CssValue, FontSpec, MenuAccent, MenuColor, PresetConfig,
    Registry, RegistryConfigItem, RegistryItem, RegistryItemCssVars, RegistryItemFile,
    RegistryItemType, SearchResults, encode_preset,
};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_shadcn-dioxus");

fn run_cli(cwd: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("failed to execute shadcn-dioxus binary")
}

fn assert_ok(output: &Output, label: &str) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "{label} failed with status {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status
    );
    stdout
}

fn write_demo_cargo_toml(project_root: &Path) -> String {
    let content = r#"[package]
name = "demo-app"
version = "0.1.0"
edition = "2024"

[dependencies]
# Keep user comment intact
dioxus = "0.7.0"
monoxus = { version = "0.4.2", features = ["native"] }
"#;
    fs::write(project_root.join("Cargo.toml"), content).unwrap();
    content.to_string()
}

fn build_offline_registry_fixture() -> TempDir {
    let dir = TempDir::new().unwrap();
    let styles_dir = dir.path().join("styles/nova");
    fs::create_dir_all(&styles_dir).unwrap();

    // 1. utils
    let mut utils = RegistryItem::new("utils", RegistryItemType::RegistryLib);
    utils.title = Some("Utils".to_string());
    utils.description = Some("Tailwind class merge helper".to_string());
    utils.dependencies = Some(vec!["tw_merge@0.1".to_string()]);
    utils.files = Some(vec![RegistryItemFile {
        path: "lib/utils.rs".to_string(),
        content: Some(include_str!("../assets/utils.rs").to_string()),
        item_type: RegistryItemType::RegistryLib,
        target: None,
    }]);

    // 2. icons (xtask-style component importing crate::lib::utils)
    let mut icons = RegistryItem::new("icons", RegistryItemType::RegistryComponent);
    icons.title = Some("Icons".to_string());
    icons.description = Some("SVG icon wrappers".to_string());
    icons.registry_dependencies = Some(vec!["utils".to_string()]);
    icons.files = Some(vec![RegistryItemFile {
        path: "components/icons.rs".to_string(),
        content: Some(
            r#"use crate::lib::utils::cn;

pub fn check_icon(extra: &str) -> String {
    cn(&["size-4 cn-logical-sides", extra])
}
"#
            .to_string(),
        ),
        item_type: RegistryItemType::RegistryComponent,
        target: None,
    }]);

    // 3. separator
    let mut separator = RegistryItem::new("separator", RegistryItemType::RegistryUi);
    separator.title = Some("Separator".to_string());
    separator.description = Some("Visually separates content".to_string());
    separator.registry_dependencies = Some(vec!["utils".to_string()]);
    separator.dependencies = Some(vec!["monoxus@0.4.2".to_string(), "lucide-dioxus@0.1".to_string()]);
    separator.files = Some(vec![RegistryItemFile {
        path: "ui/separator.rs".to_string(),
        content: Some(
            r#"use crate::lib::utils::cn;

pub fn separator_class(extra: &str) -> String {
    cn(&["bg-border shrink-0", extra])
}
"#
            .to_string(),
        ),
        item_type: RegistryItemType::RegistryUi,
        target: None,
    }]);

    // 4. button-group -> separator
    let mut button_group = RegistryItem::new("button-group", RegistryItemType::RegistryUi);
    button_group.title = Some("Button Group".to_string());
    button_group.description = Some("Groups related buttons together".to_string());
    button_group.registry_dependencies = Some(vec!["separator".to_string()]);
    button_group.dependencies = Some(vec!["monoxus@0.4.2".to_string()]);
    button_group.files = Some(vec![RegistryItemFile {
        path: "ui/button-group.rs".to_string(),
        content: Some(
            r#"use crate::components::ui::separator::separator_class;
use crate::lib::utils::cn;

pub fn button_group_class() -> String {
    let sep = separator_class("mx-1");
    cn(&["inline-flex items-center", &sep])
}
"#
            .to_string(),
        ),
        item_type: RegistryItemType::RegistryUi,
        target: None,
    }]);

    // 5. theme-demo with cssVars + css tree
    let mut theme_demo = RegistryItem::new("theme-demo", RegistryItemType::RegistryTheme);
    theme_demo.title = Some("Theme Demo".to_string());
    theme_demo.description = Some("Custom theme CSS variables".to_string());
    theme_demo.css_vars = Some(RegistryItemCssVars {
        theme: Some(BTreeMap::from([(
            "--font-heading".to_string(),
            "var(--font-sans)".to_string(),
        )])),
        light: Some(BTreeMap::from([(
            "--brand".to_string(),
            "oklch(0.6 0.2 250)".to_string(),
        )])),
        dark: Some(BTreeMap::from([(
            "--brand".to_string(),
            "oklch(0.75 0.2 250)".to_string(),
        )])),
    });
    theme_demo.css = Some(BTreeMap::from([(
        "@keyframes pulse-ring".to_string(),
        CssValue::Map(BTreeMap::from([
            (
                "0%".to_string(),
                CssValue::Map(BTreeMap::from([("opacity".to_string(), CssValue::String("1".to_string()))])),
            ),
            (
                "100%".to_string(),
                CssValue::Map(BTreeMap::from([("opacity".to_string(), CssValue::String("0".to_string()))])),
            ),
        ])),
    )]));

    // 6. menu-demo exercising all class transformers
    let mut menu_demo = RegistryItem::new("menu-demo", RegistryItemType::RegistryUi);
    menu_demo.title = Some("Menu Demo".to_string());
    menu_demo.description = Some("Dropdown menu with translucent & heading classes".to_string());
    menu_demo.files = Some(vec![RegistryItemFile {
        path: "ui/menu-demo.rs".to_string(),
        content: Some(
            r#"pub fn menu_surface_classes() -> &'static str {
    "rounded-md cn-menu-target cn-menu-translucent cn-logical-sides"
}

pub fn menu_heading_classes() -> &'static str {
    "text-sm cn-font-heading cn-rtl-flip"
}
"#
            .to_string(),
        ),
        item_type: RegistryItemType::RegistryUi,
        target: None,
    }]);

    // 7. evil-traversal (malicious path traversal item)
    let mut evil = RegistryItem::new("evil-traversal", RegistryItemType::RegistryFile);
    evil.title = Some("Evil Traversal".to_string());
    evil.files = Some(vec![RegistryItemFile {
        path: "evil.rs".to_string(),
        content: Some("pub fn pwned() {}\n".to_string()),
        item_type: RegistryItemType::RegistryFile,
        target: Some("../../evil.rs".to_string()),
    }]);

    let items = vec![
        utils,
        icons,
        separator,
        button_group,
        theme_demo,
        menu_demo,
        evil,
    ];

    for item in &items {
        let json = serde_json::to_string_pretty(item).unwrap();
        fs::write(styles_dir.join(format!("{}.json", item.name)), json).unwrap();
    }

    let catalog = Registry {
        schema: None,
        name: "offline-fixture".to_string(),
        homepage: "https://example.local".to_string(),
        include: None,
        items,
        pagination: None,
    };
    fs::write(
        styles_dir.join("registry.json"),
        serde_json::to_string_pretty(&catalog).unwrap(),
    )
    .unwrap();

    dir
}

#[test]
fn e2e_init_add_dry_run_idempotency_and_theme() {
    let registry = build_offline_registry_fixture();
    let reg_str = registry.path().to_string_lossy().into_owned();
    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());

    // 1. init -y --defaults --registry <dir>
    let init_out = run_cli(
        project.path(),
        &["init", "-y", "--defaults", "--registry", &reg_str],
    );
    assert_ok(&init_out, "init");

    assert!(project.path().join("components.json").is_file());
    assert!(project.path().join("assets/input.css").is_file());
    assert!(project.path().join("src/lib/utils.rs").is_file());
    assert_eq!(
        fs::read_to_string(project.path().join("src/lib/mod.rs")).unwrap(),
        "pub mod utils;\n"
    );
    let cargo_after_init = fs::read_to_string(project.path().join("Cargo.toml")).unwrap();
    assert!(cargo_after_init.contains(r#"tw_merge = "0.1""#));
    assert!(cargo_after_init.contains("# Keep user comment intact"));

    // 2. add button-group --dry-run / --diff / --view -> zero disk writes
    let dry_out = run_cli(
        project.path(),
        &["add", "button-group", "--dry-run", "--registry", &reg_str],
    );
    let dry_stdout = assert_ok(&dry_out, "add --dry-run");
    assert!(dry_stdout.contains("src/components/ui/button_group.rs"));
    assert!(dry_stdout.contains("src/components/ui/separator.rs"));
    assert!(!project.path().join("src/components/ui/button_group.rs").exists());
    assert!(!project.path().join("src/components/ui/separator.rs").exists());

    let diff_out = run_cli(
        project.path(),
        &["add", "button-group", "--diff", "--registry", &reg_str],
    );
    let diff_stdout = assert_ok(&diff_out, "add --diff");
    assert!(diff_stdout.contains("--- a/src/components/ui/button_group.rs"));
    assert!(diff_stdout.contains("+++ b/src/components/ui/button_group.rs"));
    assert!(!project.path().join("src/components/ui/button_group.rs").exists());

    let view_out = run_cli(
        project.path(),
        &[
            "add",
            "button-group",
            "--view",
            "separator",
            "--registry",
            &reg_str,
        ],
    );
    let view_stdout = assert_ok(&view_out, "add --view");
    assert!(view_stdout.contains("=== src/components/ui/separator.rs ==="));
    assert!(view_stdout.contains("pub fn separator_class"));
    assert!(!view_stdout.contains("=== src/components/ui/button_group.rs ==="));
    assert!(!project.path().join("src/components/ui/separator.rs").exists());

    // 3. add button-group --no-deps-install -> writes files + mod.rs, leaves Cargo.toml untouched
    let cargo_before_add = fs::read_to_string(project.path().join("Cargo.toml")).unwrap();
    let add_no_deps = run_cli(
        project.path(),
        &[
            "add",
            "button-group",
            "--no-deps-install",
            "--registry",
            &reg_str,
        ],
    );
    assert_ok(&add_no_deps, "add --no-deps-install");

    assert!(project.path().join("src/components/ui/button_group.rs").is_file());
    assert!(project.path().join("src/components/ui/separator.rs").is_file());
    let ui_mod = fs::read_to_string(project.path().join("src/components/ui/mod.rs")).unwrap();
    assert!(ui_mod.contains("pub mod button_group;"));
    assert!(ui_mod.contains("pub mod separator;"));
    let comp_mod = fs::read_to_string(project.path().join("src/components/mod.rs")).unwrap();
    assert_eq!(comp_mod, "pub mod ui;\n");
    assert_eq!(
        fs::read_to_string(project.path().join("Cargo.toml")).unwrap(),
        cargo_before_add,
        "--no-deps-install must not modify Cargo.toml"
    );

    // 4. Re-running add button-group -> idempotent mod.rs & Cargo.toml (comments preserved, no duplicates)
    let rerun1 = run_cli(
        project.path(),
        &["add", "button-group", "--registry", &reg_str],
    );
    assert_ok(&rerun1, "add rerun 1");
    let rerun2 = run_cli(
        project.path(),
        &["add", "button-group", "--registry", &reg_str],
    );
    assert_ok(&rerun2, "add rerun 2");

    let ui_mod_after = fs::read_to_string(project.path().join("src/components/ui/mod.rs")).unwrap();
    assert_eq!(ui_mod_after.matches("pub mod button_group;").count(), 1);
    assert_eq!(ui_mod_after.matches("pub mod separator;").count(), 1);

    let comp_mod_after = fs::read_to_string(project.path().join("src/components/mod.rs")).unwrap();
    assert_eq!(comp_mod_after.matches("pub mod ui;").count(), 1);

    let cargo_after_reruns = fs::read_to_string(project.path().join("Cargo.toml")).unwrap();
    assert!(cargo_after_reruns.contains("# Keep user comment intact"));
    assert_eq!(cargo_after_reruns.matches("lucide-dioxus").count(), 1);
    assert_eq!(cargo_after_reruns.matches("monoxus").count(), 1);

    // Theme CSS update
    let theme_out = run_cli(
        project.path(),
        &["add", "theme-demo", "--registry", &reg_str],
    );
    assert_ok(&theme_out, "add theme-demo");
    let css_after = fs::read_to_string(project.path().join("assets/input.css")).unwrap();
    assert!(css_after.contains("--brand: oklch(0.6 0.2 250);"));
    assert!(css_after.contains("--font-heading: var(--font-sans);"));
    assert!(css_after.contains("@keyframes pulse-ring"));
}

#[test]
fn e2e_menu_and_font_transforms_produce_valid_rust() {
    let registry = build_offline_registry_fixture();
    let reg_str = registry.path().to_string_lossy().into_owned();
    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());

    let mut cfg = ComponentsJson::default();
    cfg.tailwind.css = "assets/input.css".to_string();
    cfg.menu_color = MenuColor::InvertedTranslucent;
    fs::write(
        project.path().join("components.json"),
        serde_json::to_string_pretty(&cfg).unwrap(),
    )
    .unwrap();
    fs::create_dir_all(project.path().join("assets")).unwrap();
    fs::write(
        project.path().join("assets/input.css"),
        "@import \"tailwindcss\";\n:root {\n  --font-heading: 'Geist', sans-serif;\n}\n",
    )
    .unwrap();

    let out = run_cli(
        project.path(),
        &["add", "menu-demo", "--registry", &reg_str],
    );
    assert_ok(&out, "add menu-demo");

    let generated =
        fs::read_to_string(project.path().join("src/components/ui/menu_demo.rs")).unwrap();
    assert!(generated.contains("dark"));
    assert!(generated.contains(TRANSLUCENT_CLASSES));
    assert!(generated.contains("font-heading"));
    assert!(!generated.contains("cn-menu-target"));
    assert!(!generated.contains("cn-menu-translucent"));
    assert!(!generated.contains("cn-font-heading"));
    assert!(!generated.contains("cn-logical-sides"));
    assert!(!generated.contains("cn-rtl-flip"));

    syn::parse_file(&generated).expect("generated menu_demo.rs must be valid Rust");
}

#[test]
fn e2e_path_traversal_rejected_fail_closed() {
    let registry = build_offline_registry_fixture();
    let reg_str = registry.path().to_string_lossy().into_owned();

    let outer = TempDir::new().unwrap();
    let project_dir = outer.path().join("workspace/app");
    fs::create_dir_all(&project_dir).unwrap();
    write_demo_cargo_toml(&project_dir);

    let init_out = run_cli(
        &project_dir,
        &["init", "-y", "--defaults", "--registry", &reg_str],
    );
    assert_ok(&init_out, "init before traversal test");

    let evil_out = run_cli(
        &project_dir,
        &["add", "evil-traversal", "--registry", &reg_str],
    );
    assert!(
        !evil_out.status.success(),
        "evil-traversal must fail closed with non-zero exit code"
    );
    let stderr = String::from_utf8_lossy(&evil_out.stderr);
    assert!(
        stderr.contains("unsafe") || stderr.contains("escapes"),
        "expected fail-closed safety message, got: {stderr}"
    );
    assert!(
        !outer.path().join("evil.rs").exists(),
        "traversal must never write outside project root"
    );

    // Also verify `init --css ../../escape.css` and `build` with traversal item name fail closed.
    let bad_css_outer = TempDir::new().unwrap();
    let bad_css_project = bad_css_outer.path().join("app");
    fs::create_dir_all(&bad_css_project).unwrap();
    write_demo_cargo_toml(&bad_css_project);
    let bad_css_out = run_cli(
        &bad_css_project,
        &["init", "-y", "--css", "../escape.css"],
    );
    assert!(
        !bad_css_out.status.success(),
        "init with traversal --css must fail closed"
    );
    assert!(!bad_css_outer.path().join("escape.css").exists());

    let bad_build_dir = TempDir::new().unwrap();
    fs::write(
        bad_build_dir.path().join("registry.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "name": "evil",
            "homepage": "https://example.com",
            "items": [{
                "name": "../../escape",
                "type": "registry:lib",
                "files": []
            }]
        }))
        .unwrap(),
    )
    .unwrap();
    let bad_build_out = run_cli(
        bad_build_dir.path(),
        &["build", "registry.json", "-o", "public/r"],
    );
    assert!(
        !bad_build_out.status.success(),
        "build with traversal item name must fail closed"
    );
    assert!(!bad_build_dir.path().join("escape.json").exists());
}

#[test]
fn e2e_diff_build_registry_build_info_view_and_search() {
    let registry = build_offline_registry_fixture();
    let reg_str = registry.path().to_string_lossy().into_owned();
    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());

    assert_ok(
        &run_cli(
            project.path(),
            &["init", "-y", "--defaults", "--registry", &reg_str],
        ),
        "init",
    );
    assert_ok(
        &run_cli(
            project.path(),
            &["add", "button-group", "--registry", &reg_str],
        ),
        "add button-group",
    );

    // Modify local separator.rs so `diff` detects a change.
    let sep_path = project.path().join("src/components/ui/separator.rs");
    fs::write(&sep_path, "// local edit\npub fn separator_class(_: &str) -> String { String::new() }\n").unwrap();

    // `diff` without arg lists separator
    let diff_scan = assert_ok(
        &run_cli(project.path(), &["diff", "--registry", &reg_str]),
        "diff scan",
    );
    assert!(diff_scan.contains("separator"));

    // `diff separator` prints unified diff
    let diff_item = assert_ok(
        &run_cli(
            project.path(),
            &["diff", "separator", "--registry", &reg_str],
        ),
        "diff separator",
    );
    assert!(diff_item.contains("--- a/src/components/ui/separator.rs"));
    assert!(diff_item.contains("-// local edit"));
    assert!(diff_item.contains("+use crate::lib::utils::cn;"));

    // `info --json`
    let info_stdout = assert_ok(&run_cli(project.path(), &["info", "--json"]), "info --json");
    let info_json: serde_json::Value = serde_json::from_str(&info_stdout).unwrap();
    assert_eq!(info_json["packageName"], "demo-app");
    assert_eq!(info_json["dioxusVersion"], "0.7.0");
    assert_eq!(info_json["monoxusVersion"], "0.4.2");
    assert_eq!(info_json["hasComponentsJson"], true);
    let ui_mods = info_json["installedUiModules"].as_array().unwrap();
    assert!(ui_mods.iter().any(|v| v == "button_group"));
    assert!(ui_mods.iter().any(|v| v == "separator"));

    // `view`
    let view_stdout = assert_ok(
        &run_cli(
            project.path(),
            &["view", "button-group", "separator", "--registry", &reg_str],
        ),
        "view",
    );
    let viewed: Vec<RegistryItem> = serde_json::from_str(&view_stdout).unwrap();
    assert_eq!(viewed.len(), 2);
    assert_eq!(viewed[0].name, "button-group");
    assert_eq!(viewed[1].name, "separator");

    // `search --query --type --limit --offset --json`
    let search_stdout = assert_ok(
        &run_cli(
            project.path(),
            &[
                "search",
                "--type",
                "registry:ui",
                "--limit",
                "2",
                "--offset",
                "0",
                "--json",
                "--registry",
                &reg_str,
            ],
        ),
        "search paginated",
    );
    let results: SearchResults = serde_json::from_str(&search_stdout).unwrap();
    assert_eq!(results.pagination.total, 3); // separator, button-group, menu-demo
    assert_eq!(results.pagination.limit, 2);
    assert_eq!(results.pagination.offset, 0);
    assert!(results.pagination.has_more);
    assert_eq!(results.items.len(), 2);

    let search_q_stdout = assert_ok(
        &run_cli(
            project.path(),
            &[
                "search",
                "--query",
                "groups related",
                "--type",
                "registry:ui",
                "--json",
                "--registry",
                &reg_str,
            ],
        ),
        "search query",
    );
    let q_results: SearchResults = serde_json::from_str(&search_q_stdout).unwrap();
    assert_eq!(q_results.pagination.total, 1);
    assert_eq!(q_results.items[0].name, "button-group");

    // `build` and `registry build`
    let author_dir = TempDir::new().unwrap();
    fs::create_dir_all(author_dir.path().join("src/ui")).unwrap();
    fs::write(
        author_dir.path().join("src/ui/badge.rs"),
        "pub fn badge() -> &'static str { \"badge\" }\n",
    )
    .unwrap();
    let manifest = Registry {
        schema: None,
        name: "author-reg".to_string(),
        homepage: "https://author.local".to_string(),
        include: None,
        items: vec![RegistryItem {
            files: Some(vec![RegistryItemFile {
                path: "src/ui/badge.rs".to_string(),
                content: None,
                item_type: RegistryItemType::RegistryUi,
                target: None,
            }]),
            ..RegistryItem::new("badge", RegistryItemType::RegistryUi)
        }],
        pagination: None,
    };
    fs::write(
        author_dir.path().join("registry.json"),
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .unwrap();

    assert_ok(
        &run_cli(author_dir.path(), &["build", "registry.json", "-o", "out1"]),
        "build",
    );
    let built_badge: RegistryItem =
        serde_json::from_str(&fs::read_to_string(author_dir.path().join("out1/badge.json")).unwrap())
            .unwrap();
    assert!(built_badge.schema.is_some());
    assert_eq!(
        built_badge.files.as_ref().unwrap()[0].content.as_deref(),
        Some("pub fn badge() -> &'static str { \"badge\" }\n")
    );
    let built_index: Vec<RegistryItem> =
        serde_json::from_str(&fs::read_to_string(author_dir.path().join("out1/index.json")).unwrap())
            .unwrap();
    assert_eq!(built_index.len(), 1);
    assert!(built_index[0].files.as_ref().unwrap()[0].content.is_none());

    assert_ok(
        &run_cli(
            author_dir.path(),
            &["registry", "build", "registry.json", "-o", "out2"],
        ),
        "registry build",
    );
    assert!(author_dir.path().join("out2/badge.json").is_file());
    assert!(author_dir.path().join("out2/index.json").is_file());
}

#[test]
fn e2e_xtask_style_utils_and_icons_import_rewrite_and_syn_parse() {
    let registry = build_offline_registry_fixture();
    let reg_str = registry.path().to_string_lossy().into_owned();
    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());

    // Initialize with custom utils alias so `crate::lib::utils` must be rewritten.
    assert_ok(
        &run_cli(
            project.path(),
            &[
                "init",
                "-y",
                "--defaults",
                "--utils-alias",
                "crate::shared::cn_utils",
                "--registry",
                &reg_str,
            ],
        ),
        "init custom utils alias",
    );

    assert_ok(
        &run_cli(
            project.path(),
            &["add", "utils", "icons", "--registry", &reg_str],
        ),
        "add utils icons",
    );

    let utils_src = fs::read_to_string(project.path().join("src/shared/cn_utils.rs")).unwrap();
    let icons_src = fs::read_to_string(project.path().join("src/components/icons.rs")).unwrap();

    assert!(
        icons_src.contains("use crate::shared::cn_utils::cn;"),
        "expected rewritten import in icons.rs, got:\n{icons_src}"
    );
    assert!(!icons_src.contains("cn-logical-sides"));

    syn::parse_file(&utils_src).expect("generated cn_utils.rs must parse cleanly");
    syn::parse_file(&icons_src).expect("generated icons.rs must parse cleanly");

    let cargo_toml = fs::read_to_string(project.path().join("Cargo.toml")).unwrap();
    assert!(cargo_toml.contains(r#"tw_merge = "0.1""#));
}

#[test]
fn e2e_apply_preset_code_only_flags_and_dry_run() {
    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());

    assert_ok(
        &run_cli(project.path(), &["init", "-y", "--defaults"]),
        "init before apply",
    );

    let custom_preset = PresetConfig {
        style: "vega".to_string(),
        base_color: "zinc".to_string(),
        theme: "blue".to_string(),
        chart_color: Some("emerald".to_string()),
        icon_library: "tabler".to_string(),
        font: "dm-sans".to_string(),
        font_heading: "lora".to_string(),
        radius: "large".to_string(),
        menu_accent: "bold".to_string(),
        menu_color: "inverted".to_string(),
    };
    let code = encode_preset(&custom_preset);

    let cfg_before = fs::read_to_string(project.path().join("components.json")).unwrap();
    let css_before = fs::read_to_string(project.path().join("assets/input.css")).unwrap();

    // 1. --dry-run must perform zero disk writes
    let dry_stdout = assert_ok(
        &run_cli(project.path(), &["apply", &code, "--dry-run"]),
        "apply --dry-run",
    );
    assert!(dry_stdout.contains("Dry run summary"));
    assert_eq!(
        fs::read_to_string(project.path().join("components.json")).unwrap(),
        cfg_before
    );
    assert_eq!(
        fs::read_to_string(project.path().join("assets/input.css")).unwrap(),
        css_before
    );

    // 2. --only theme updates components.json & theme vars, but does NOT inject Google Fonts @import
    assert_ok(
        &run_cli(project.path(), &["apply", &code, "--only", "theme"]),
        "apply --only theme",
    );
    let cfg_after_theme: ComponentsJson =
        serde_json::from_str(&fs::read_to_string(project.path().join("components.json")).unwrap())
            .unwrap();
    assert_eq!(cfg_after_theme.style, "vega");
    assert_eq!(cfg_after_theme.tailwind.base_color, "zinc");
    assert_eq!(cfg_after_theme.icon_library.as_deref(), Some("tabler"));
    assert_eq!(cfg_after_theme.menu_color, MenuColor::Inverted);
    assert_eq!(cfg_after_theme.menu_accent, MenuAccent::Bold);
    assert_eq!(cfg_after_theme.tailwind.css, "assets/input.css");

    let css_after_theme = fs::read_to_string(project.path().join("assets/input.css")).unwrap();
    assert!(css_after_theme.contains("--radius: 0.875rem;"));
    assert!(
        !css_after_theme.contains("fonts.googleapis.com"),
        "theme-only apply must not inject Google Fonts import"
    );

    // 3. --only font injects Google Fonts @import and @theme inline font variables
    assert_ok(
        &run_cli(
            project.path(),
            &["apply", "--preset", &code, "--only", "font"],
        ),
        "apply --only font",
    );
    let css_after_font = fs::read_to_string(project.path().join("assets/input.css")).unwrap();
    assert!(css_after_font.contains("https://fonts.googleapis.com/css2?"));
    assert!(css_after_font.contains("DM+Sans"));
    assert!(css_after_font.contains("Lora"));
    assert!(css_after_font.contains("--font-sans:"));
    assert!(css_after_font.contains("--font-heading:"));

    // 4. Conflicting positional + --preset and unknown --only must fail
    let conflict = run_cli(project.path(), &["apply", &code, "--preset", &code]);
    assert!(!conflict.status.success());

    let bad_only = run_cli(project.path(), &["apply", &code, "--only", "bogus"]);
    assert!(!bad_only.status.success());

    // 5. Idempotency: re-applying the same preset produces no changes
    let cfg_before_idem = fs::read_to_string(project.path().join("components.json")).unwrap();
    let css_before_idem = fs::read_to_string(project.path().join("assets/input.css")).unwrap();
    let idem_out = assert_ok(
        &run_cli(project.path(), &["apply", &code]),
        "apply idempotent rerun",
    );
    assert!(idem_out.contains("already up to date"));
    assert_eq!(
        fs::read_to_string(project.path().join("components.json")).unwrap(),
        cfg_before_idem
    );
    assert_eq!(
        fs::read_to_string(project.path().join("assets/input.css")).unwrap(),
        css_before_idem
    );

    // 6. Cross-preset --only theme preserves existing fonts, and --only font preserves existing theme
    let second_preset = PresetConfig {
        style: "maia".to_string(),
        base_color: "stone".to_string(),
        theme: "rose".to_string(),
        chart_color: Some("teal".to_string()),
        icon_library: "phosphor".to_string(),
        font: "geist".to_string(),
        font_heading: "playfair-display".to_string(),
        radius: "small".to_string(),
        menu_accent: "subtle".to_string(),
        menu_color: "default".to_string(),
    };
    let second_code = encode_preset(&second_preset);

    assert_ok(
        &run_cli(project.path(), &["apply", &second_code, "--only", "theme"]),
        "apply second preset --only theme",
    );
    let cfg_second_theme: ComponentsJson =
        serde_json::from_str(&fs::read_to_string(project.path().join("components.json")).unwrap())
            .unwrap();
    assert_eq!(cfg_second_theme.style, "maia");
    assert_eq!(cfg_second_theme.tailwind.base_color, "stone");
    let css_second_theme = fs::read_to_string(project.path().join("assets/input.css")).unwrap();
    assert!(css_second_theme.contains("--radius: 0.45rem;"));
    assert!(
        css_second_theme.contains("DM+Sans") && css_second_theme.contains("Lora"),
        "theme-only apply must preserve existing fonts"
    );
    assert!(
        !css_second_theme.contains("Playfair+Display"),
        "theme-only apply must not inject second preset fonts"
    );

    assert_ok(
        &run_cli(project.path(), &["apply", &second_code, "--only", "font"]),
        "apply second preset --only font",
    );
    let css_second_font = fs::read_to_string(project.path().join("assets/input.css")).unwrap();
    assert!(css_second_font.contains("Geist"));
    assert!(css_second_font.contains("Playfair+Display"));
    assert!(
        css_second_font.contains("--radius: 0.45rem;"),
        "font-only apply must preserve existing theme tokens"
    );

    // 7. file:///.../preset.json?only=theme loads cleanly and strips all --font-* keys on theme-only
    let payload_path = project.path().join("custom-preset.json");
    let payload_json = serde_json::json!({
        "cssVars": {
            "theme": {
                "--font-mono": "'JetBrains Mono', monospace",
                "--tracking-tight": "-0.02em"
            },
            "light": {
                "radius": "0.5rem"
            },
            "dark": {}
        }
    });
    fs::write(
        &payload_path,
        serde_json::to_string_pretty(&payload_json).unwrap(),
    )
    .unwrap();
    let file_uri = format!("file://{}?only=theme", payload_path.display());
    assert_ok(
        &run_cli(project.path(), &["apply", &file_uri]),
        "apply file:// preset JSON with ?only=theme",
    );
    let css_after_uri = fs::read_to_string(project.path().join("assets/input.css")).unwrap();
    assert!(css_after_uri.contains("--radius: 0.5rem;"));
    assert!(css_after_uri.contains("--tracking-tight: -0.02em;"));
    assert!(
        !css_after_uri.contains("JetBrains Mono"),
        "theme-only apply must strip --font-mono from cssVars.theme"
    );

    // 8. Unsafe tailwind.css path outside project root is rejected fail-closed
    let mut unsafe_cfg = cfg_second_theme;
    unsafe_cfg.tailwind.css = "../../outside.css".to_string();
    fs::write(
        project.path().join("components.json"),
        serde_json::to_string_pretty(&unsafe_cfg).unwrap(),
    )
    .unwrap();
    let unsafe_apply = run_cli(project.path(), &["apply", &code]);
    assert!(
        !unsafe_apply.status.success(),
        "apply must reject tailwind.css outside project root"
    );
}

#[test]
fn e2e_preset_decode_resolve_encode_url_open() {
    let project = TempDir::new().unwrap();

    // 1. Decode V2 code (`b0`)
    let decode_b0 = assert_ok(
        &run_cli(project.path(), &["preset", "decode", "b0", "--json"]),
        "preset decode b0",
    );
    let b0_json: serde_json::Value = serde_json::from_str(&decode_b0).unwrap();
    assert_eq!(b0_json["version"], "v2");
    assert_eq!(b0_json["style"], "nova");
    assert_eq!(b0_json["baseColor"], "neutral");
    assert_eq!(b0_json["chartColor"], "neutral");
    assert_eq!(b0_json["canonicalCode"], "b0");
    assert_eq!(b0_json["derived"].as_array().unwrap().len(), 0);
    assert_eq!(
        b0_json["url"],
        format!("{DEFAULT_SITE_ORIGIN}/create?preset=b0")
    );

    // 2. Decode V1 code (`a0`) -> derives chartColor = "blue" via v1_chart_color_for_base("neutral")
    let decode_a0 = assert_ok(
        &run_cli(project.path(), &["preset", "decode", "a0", "--json"]),
        "preset decode a0",
    );
    let a0_json: serde_json::Value = serde_json::from_str(&decode_a0).unwrap();
    assert_eq!(a0_json["version"], "v1");
    assert_eq!(a0_json["chartColor"], "blue");
    assert_eq!(a0_json["derived"], serde_json::json!(["chartColor"]));
    assert!(a0_json["canonicalCode"].as_str().unwrap().starts_with('b'));

    // 2b. Decode V1 code where baseColor != theme (stone + rose -> chartColor = lime, matching resolve)
    let v1_stone_rose = format!(
        "a{}",
        shadcn_dioxus_schema::to_base62((1u64 << 28) | (16u64 << 22))
    );
    let decode_v1 = assert_ok(
        &run_cli(project.path(), &["preset", "decode", &v1_stone_rose, "--json"]),
        "preset decode v1 stone+rose",
    );
    let v1_json: serde_json::Value = serde_json::from_str(&decode_v1).unwrap();
    assert_eq!(v1_json["version"], "v1");
    assert_eq!(v1_json["baseColor"], "stone");
    assert_eq!(v1_json["theme"], "rose");
    assert_eq!(v1_json["chartColor"], "lime");
    assert_eq!(v1_json["derived"], serde_json::json!(["chartColor"]));
    let canonical_v1 = v1_json["canonicalCode"].as_str().unwrap();

    let resolve_v1 = assert_ok(
        &run_cli(project.path(), &["preset", "resolve", &v1_stone_rose, "--json"]),
        "preset resolve v1 stone+rose",
    );
    let resolve_canonical = assert_ok(
        &run_cli(project.path(), &["preset", "resolve", canonical_v1, "--json"]),
        "preset resolve canonical v1 stone+rose",
    );
    let res_v1_json: serde_json::Value = serde_json::from_str(&resolve_v1).unwrap();
    let res_canon_json: serde_json::Value = serde_json::from_str(&resolve_canonical).unwrap();
    assert_eq!(
        res_v1_json["cssVars"]["light"]["chart-1"],
        res_canon_json["cssVars"]["light"]["chart-1"]
    );

    // 2c. Decode V1 code with baseColor = "gray" + theme = "rose" -> canonicalizes gray -> neutral -> blue
    let v1_gray_rose = format!(
        "a{}",
        shadcn_dioxus_schema::to_base62((3u64 << 28) | (16u64 << 22))
    );
    let decode_v1_gray = assert_ok(
        &run_cli(project.path(), &["preset", "decode", &v1_gray_rose, "--json"]),
        "preset decode v1 gray+rose",
    );
    let v1_gray_json: serde_json::Value = serde_json::from_str(&decode_v1_gray).unwrap();
    assert_eq!(v1_gray_json["baseColor"], "gray");
    assert_eq!(v1_gray_json["theme"], "rose");
    assert_eq!(v1_gray_json["chartColor"], "blue");

    // 3. Resolve preset -> light/dark/theme CSS vars + googleFontsUrl
    let resolve_out = assert_ok(
        &run_cli(project.path(), &["preset", "resolve", "b0", "--json"]),
        "preset resolve b0",
    );
    let resolved_json: serde_json::Value = serde_json::from_str(&resolve_out).unwrap();
    assert!(resolved_json["cssVars"]["light"]["background"].is_string());
    assert!(resolved_json["cssVars"]["dark"]["background"].is_string());
    assert!(resolved_json["cssVars"]["theme"]["--font-sans"].is_string());
    assert!(
        resolved_json["googleFontsUrl"]
            .as_str()
            .unwrap()
            .contains("fonts.googleapis.com")
    );

    // 4. Encode custom preset and round-trip through decode
    let encoded_code = assert_ok(
        &run_cli(
            project.path(),
            &[
                "preset",
                "encode",
                "--style",
                "maia",
                "--base-color",
                "stone",
                "--theme",
                "rose",
                "--chart-color",
                "teal",
                "--icon-library",
                "phosphor",
                "--font",
                "geist",
                "--font-heading",
                "playfair-display",
                "--radius",
                "small",
                "--menu-accent",
                "bold",
                "--menu-color",
                "inverted-translucent",
            ],
        ),
        "preset encode",
    );
    let encoded_code = encoded_code.trim();
    assert!(encoded_code.starts_with('b'));

    let roundtrip = assert_ok(
        &run_cli(
            project.path(),
            &["preset", "decode", encoded_code, "--json"],
        ),
        "preset decode roundtrip",
    );
    let rt_json: serde_json::Value = serde_json::from_str(&roundtrip).unwrap();
    assert_eq!(rt_json["style"], "maia");
    assert_eq!(rt_json["baseColor"], "stone");
    assert_eq!(rt_json["theme"], "rose");
    assert_eq!(rt_json["chartColor"], "teal");
    assert_eq!(rt_json["iconLibrary"], "phosphor");
    assert_eq!(rt_json["font"], "geist");
    assert_eq!(rt_json["fontHeading"], "playfair-display");
    assert_eq!(rt_json["radius"], "small");
    assert_eq!(rt_json["menuAccent"], "bold");
    assert_eq!(rt_json["menuColor"], "inverted-translucent");

    // Invalid option fails fast
    let bad_encode = run_cli(project.path(), &["preset", "encode", "--style", "nonexistent"]);
    assert!(!bad_encode.status.success());

    // 5. URL formatting (studio | init | md) & open --print-only
    let studio_url = assert_ok(
        &run_cli(
            project.path(),
            &[
                "preset",
                "url",
                "b0",
                "--base-url",
                "https://preview.local",
                "--format",
                "studio",
            ],
        ),
        "preset url studio",
    );
    assert_eq!(studio_url.trim(), "https://preview.local/create?preset=b0");

    let init_url = assert_ok(
        &run_cli(
            project.path(),
            &[
                "preset",
                "url",
                "b0",
                "--base-url",
                "https://preview.local/",
                "--format",
                "init",
            ],
        ),
        "preset url init",
    );
    assert_eq!(init_url.trim(), "https://preview.local/init?preset=b0");

    let md_url = assert_ok(
        &run_cli(
            project.path(),
            &[
                "preset",
                "url",
                "b0",
                "--base-url",
                "https://preview.local",
                "--format",
                "md",
            ],
        ),
        "preset url md",
    );
    assert_eq!(md_url.trim(), "https://preview.local/init.md?preset=b0");

    let open_out = assert_ok(
        &run_cli(
            project.path(),
            &[
                "preset",
                "open",
                "b0",
                "--base-url",
                "https://preview.local",
                "--print-only",
            ],
        ),
        "preset open --print-only",
    );
    assert_eq!(open_out.trim(), "https://preview.local/create?preset=b0");
}

#[test]
fn e2e_registry_add_and_validate() {
    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());
    assert_ok(
        &run_cli(project.path(), &["init", "-y", "--defaults"]),
        "init before registry add",
    );

    // 1. Add authenticated namespaced registry
    assert_ok(
        &run_cli(
            project.path(),
            &[
                "registry",
                "add",
                "@acme",
                "https://acme.dev/r/{name}.json",
                "--header",
                "Authorization: Bearer ${E2E_ACME_TOKEN}",
                "--param",
                "v=2",
            ],
        ),
        "registry add @acme",
    );

    let cfg: ComponentsJson =
        serde_json::from_str(&fs::read_to_string(project.path().join("components.json")).unwrap())
            .unwrap();
    match cfg.registries.get("@acme").expect("@acme configured") {
        RegistryConfigItem::Advanced {
            url,
            params,
            headers,
        } => {
            assert_eq!(url, "https://acme.dev/r/{name}.json");
            assert_eq!(
                params.as_ref().unwrap().get("v").map(String::as_str),
                Some("2")
            );
            assert_eq!(
                headers
                    .as_ref()
                    .unwrap()
                    .get("Authorization")
                    .map(String::as_str),
                Some("Bearer ${E2E_ACME_TOKEN}")
            );
        }
        other => panic!("expected Advanced registry config, got {other:?}"),
    }

    // Duplicate without --force preserves existing config
    assert_ok(
        &run_cli(
            project.path(),
            &["registry", "add", "@acme", "https://other.dev/r/{name}.json"],
        ),
        "registry add duplicate without --force",
    );
    let cfg_preserved: ComponentsJson =
        serde_json::from_str(&fs::read_to_string(project.path().join("components.json")).unwrap())
            .unwrap();
    assert_eq!(
        cfg_preserved.registries.get("@acme").unwrap().url(),
        "https://acme.dev/r/{name}.json"
    );

    // Duplicate WITH --force overwrites existing config
    assert_ok(
        &run_cli(
            project.path(),
            &[
                "registry",
                "add",
                "@acme",
                "https://forced.dev/r/{name}.json",
                "--header",
                "Authorization: Bearer ${E2E_ACME_TOKEN}",
                "--force",
            ],
        ),
        "registry add duplicate with --force",
    );
    let cfg_forced: ComponentsJson =
        serde_json::from_str(&fs::read_to_string(project.path().join("components.json")).unwrap())
            .unwrap();
    assert_eq!(
        cfg_forced.registries.get("@acme").unwrap().url(),
        "https://forced.dev/r/{name}.json"
    );

    // Reject reserved @shadcn, missing {name}, and unclosed ${VAR
    assert!(
        !run_cli(
            project.path(),
            &["registry", "add", "@shadcn", "https://evil.dev/{name}.json"],
        )
        .status
        .success()
    );
    assert!(
        !run_cli(
            project.path(),
            &["registry", "add", "@bad", "https://bad.dev/static.json"],
        )
        .status
        .success()
    );
    assert!(
        !run_cli(
            project.path(),
            &[
                "registry",
                "add",
                "@badenv",
                "https://bad.dev/{name}.json",
                "--header",
                "Authorization: Bearer ${UNCLOSED",
            ],
        )
        .status
        .success()
    );

    // 2. Fail-closed validation of @acme when E2E_ACME_TOKEN is missing vs present
    let missing_env = Command::new(BIN)
        .current_dir(project.path())
        .env_remove("E2E_ACME_TOKEN")
        .args(["registry", "validate", "@acme", "--json"])
        .output()
        .unwrap();
    assert!(
        !missing_env.status.success(),
        "registry validate @acme must fail closed when env var is missing"
    );
    let missing_json: serde_json::Value =
        serde_json::from_slice(&missing_env.stdout).unwrap();
    assert_eq!(missing_json["valid"], false);

    let present_env = Command::new(BIN)
        .current_dir(project.path())
        .env("E2E_ACME_TOKEN", "secret-token")
        .args(["registry", "validate", "@acme", "--json"])
        .output()
        .unwrap();
    let present_stdout = assert_ok(&present_env, "registry validate @acme with env");
    let present_json: serde_json::Value = serde_json::from_str(&present_stdout).unwrap();
    assert_eq!(present_json["valid"], true);

    // 3. Local registry.json validation: valid manifest passes, invalid manifest fails
    let author_dir = TempDir::new().unwrap();
    fs::create_dir_all(author_dir.path().join("src/ui")).unwrap();
    fs::write(
        author_dir.path().join("src/ui/pill.rs"),
        "pub fn pill() {}\n",
    )
    .unwrap();
    let valid_manifest = Registry {
        schema: None,
        name: "valid-reg".to_string(),
        homepage: "https://valid.local".to_string(),
        include: None,
        items: vec![RegistryItem {
            files: Some(vec![RegistryItemFile {
                path: "src/ui/pill.rs".to_string(),
                content: None,
                item_type: RegistryItemType::RegistryUi,
                target: None,
            }]),
            ..RegistryItem::new("pill", RegistryItemType::RegistryUi)
        }],
        pagination: None,
    };
    fs::write(
        author_dir.path().join("registry.json"),
        serde_json::to_string_pretty(&valid_manifest).unwrap(),
    )
    .unwrap();

    let valid_out = assert_ok(
        &run_cli(
            author_dir.path(),
            &["registry", "validate", "registry.json", "--json"],
        ),
        "registry validate valid local manifest",
    );
    let valid_json: serde_json::Value = serde_json::from_str(&valid_out).unwrap();
    assert_eq!(valid_json["valid"], true);
    assert_eq!(valid_json["items"], 1);

    // Invalid manifest: duplicate name + missing source file + path traversal
    let bad_manifest = Registry {
        schema: None,
        name: "bad-reg".to_string(),
        homepage: "https://bad.local".to_string(),
        include: None,
        items: vec![
            RegistryItem {
                files: Some(vec![RegistryItemFile {
                    path: "src/ui/missing.rs".to_string(),
                    content: None,
                    item_type: RegistryItemType::RegistryUi,
                    target: Some("../../escape.rs".to_string()),
                }]),
                ..RegistryItem::new("dup", RegistryItemType::RegistryUi)
            },
            RegistryItem::new("dup", RegistryItemType::RegistryUi),
        ],
        pagination: None,
    };
    fs::write(
        author_dir.path().join("bad.json"),
        serde_json::to_string_pretty(&bad_manifest).unwrap(),
    )
    .unwrap();

    let bad_out = run_cli(
        author_dir.path(),
        &["registry", "validate", "bad.json", "--json"],
    );
    assert!(!bad_out.status.success());
    let bad_json: serde_json::Value = serde_json::from_slice(&bad_out.stdout).unwrap();
    assert_eq!(bad_json["valid"], false);
    assert!(bad_json["diagnostics"].as_array().unwrap().len() >= 3);

    // Item name traversal (`../../escape`) with empty files must fail validation
    let traversal_manifest = Registry {
        schema: None,
        name: "traversal-reg".to_string(),
        homepage: "https://bad.local".to_string(),
        include: None,
        items: vec![RegistryItem {
            files: Some(vec![]),
            ..RegistryItem::new("../../escape", RegistryItemType::RegistryUi)
        }],
        pagination: None,
    };
    fs::write(
        author_dir.path().join("traversal.json"),
        serde_json::to_string_pretty(&traversal_manifest).unwrap(),
    )
    .unwrap();
    let trav_out = run_cli(
        author_dir.path(),
        &["registry", "validate", "traversal.json", "--json"],
    );
    assert!(!trav_out.status.success());
    let trav_json: serde_json::Value = serde_json::from_slice(&trav_out.stdout).unwrap();
    assert_eq!(trav_json["valid"], false);
    assert!(
        trav_json["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["message"].as_str().unwrap_or("").contains("unsafe name"))
    );

    // Invalid GitHub ref `owner/repo#--bad` must fail validation
    let bad_gh = run_cli(
        author_dir.path(),
        &["registry", "validate", "owner/repo#--bad", "--json"],
    );
    assert!(!bad_gh.status.success());
    let bad_gh_json: serde_json::Value = serde_json::from_slice(&bad_gh.stdout).unwrap();
    assert_eq!(bad_gh_json["valid"], false);
}

#[test]
fn e2e_docs_local_source_raw_and_json() {
    let project = TempDir::new().unwrap();
    let docs_dir = TempDir::new().unwrap();
    fs::create_dir_all(docs_dir.path().join("components")).unwrap();
    let button_md = r#"---
title: Button
description: Displays a button or a component that looks like a button.
---

# Button

## Installation

Add the button component using the CLI.

## Usage

Render `Button { "Click me" }`.
"#;
    fs::write(docs_dir.path().join("components/button.md"), button_md).unwrap();
    let docs_dir_str = docs_dir.path().to_string_lossy().into_owned();

    // 1. --raw output
    let raw_out = assert_ok(
        &run_cli(
            project.path(),
            &["docs", "button", "--source", &docs_dir_str, "--raw"],
        ),
        "docs button --raw",
    );
    assert!(raw_out.contains("## Installation"));
    assert!(raw_out.contains("Render `Button"));

    // 2. --json structured output
    let json_out = assert_ok(
        &run_cli(
            project.path(),
            &["docs", "button", "--source", &docs_dir_str, "--json"],
        ),
        "docs button --json",
    );
    let parsed: serde_json::Value = serde_json::from_str(&json_out).unwrap();
    assert_eq!(parsed["component"], "button");
    assert_eq!(parsed["title"], "Button");
    assert_eq!(
        parsed["description"],
        "Displays a button or a component that looks like a button."
    );
    assert_eq!(
        parsed["sections"],
        serde_json::json!(["Installation", "Usage"])
    );
    assert!(parsed["markdown"].as_str().unwrap().contains("## Usage"));

    // 3. Local workspace fallback (`site/public/docs/components/card.md`)
    fs::create_dir_all(project.path().join("site/public/docs/components")).unwrap();
    fs::write(
        project.path().join("site/public/docs/components/card.md"),
        "# Card\n\nDisplays a card container.\n\n## Examples\n",
    )
    .unwrap();
    let local_out = assert_ok(
        &run_cli(project.path(), &["docs", "card", "--json"]),
        "docs card local fallback",
    );
    let local_json: serde_json::Value = serde_json::from_str(&local_out).unwrap();
    assert_eq!(local_json["title"], "Card");
    assert_eq!(local_json["description"], "Displays a card container.");

    // 3b. Blockquote `> Description` format matching real workspace docs (`site/public/docs/components/button.md`)
    fs::write(
        project.path().join("site/public/docs/components/badge.md"),
        "# Badge\n\n> Displays a badge or a component that looks like a badge.\n\n## Installation\n\nInstall via CLI.\n",
    )
    .unwrap();
    let blockquote_out = assert_ok(
        &run_cli(project.path(), &["docs", "badge", "--json"]),
        "docs badge blockquote description",
    );
    let blockquote_json: serde_json::Value = serde_json::from_str(&blockquote_out).unwrap();
    assert_eq!(blockquote_json["title"], "Badge");
    assert_eq!(
        blockquote_json["description"],
        "Displays a badge or a component that looks like a badge."
    );
    assert_eq!(
        blockquote_json["sections"],
        serde_json::json!(["Installation"])
    );

    // 4. Path traversal rejected fail-closed
    let traversal = run_cli(
        project.path(),
        &["docs", "../secret", "--source", &docs_dir_str],
    );
    assert!(!traversal.status.success());
}

#[test]
fn e2e_update_dry_run_and_apply() {
    let registry = build_offline_registry_fixture();
    let reg_str = registry.path().to_string_lossy().into_owned();
    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());

    assert_ok(
        &run_cli(
            project.path(),
            &["init", "-y", "--defaults", "--registry", &reg_str],
        ),
        "init before update",
    );
    assert_ok(
        &run_cli(
            project.path(),
            &["add", "button-group", "--registry", &reg_str],
        ),
        "add button-group before update",
    );

    // Mutate local separator.rs so it becomes outdated relative to the registry
    let sep_path = project.path().join("src/components/ui/separator.rs");
    let stale_content = "// stale local version\npub fn separator_class(_: &str) -> String { String::new() }\n";
    fs::write(&sep_path, stale_content).unwrap();

    // 1. `update --dry-run` detects separator as outdated and writes nothing
    let dry_out = assert_ok(
        &run_cli(
            project.path(),
            &["update", "--dry-run", "--registry", &reg_str],
        ),
        "update --dry-run",
    );
    assert!(dry_out.contains("[outdated]"));
    assert!(dry_out.contains("separator"));
    assert_eq!(fs::read_to_string(&sep_path).unwrap(), stale_content);

    // 2. `update` applies the registry version
    let apply_out = assert_ok(
        &run_cli(project.path(), &["update", "--registry", &reg_str]),
        "update apply",
    );
    assert!(apply_out.contains("Updated 1 component(s)"));
    let restored = fs::read_to_string(&sep_path).unwrap();
    assert!(restored.contains("bg-border shrink-0"));
    assert!(!restored.contains("stale local version"));

    // 3. Re-running `update` reports all checked components are up to date
    let rerun_out = assert_ok(
        &run_cli(project.path(), &["update", "--registry", &reg_str]),
        "update rerun",
    );
    assert!(rerun_out.contains("up to date"));
}

#[test]
fn e2e_add_applies_fonts_env_vars_and_tw_prefix() {
    let reg_dir = TempDir::new().unwrap();
    let styles_dir = reg_dir.path().join("styles/nova");
    fs::create_dir_all(&styles_dir).unwrap();

    let mut font_item = RegistryItem::new("font-inter", RegistryItemType::RegistryFont);
    font_item.font = Some(FontSpec {
        family: "Inter".to_string(),
        provider: "google".to_string(),
        import: "Inter".to_string(),
        variable: "--font-sans".to_string(),
        weight: Some(vec!["400".to_string(), "700".to_string()]),
        subsets: Some(vec!["latin".to_string()]),
        selector: None,
        dependency: None,
    });

    let mut prefixed_card = RegistryItem::new("prefixed-card", RegistryItemType::RegistryUi);
    prefixed_card.registry_dependencies = Some(vec!["font-inter".to_string()]);
    prefixed_card.env_vars = Some(BTreeMap::from([
        ("API_KEY".to_string(), "changeme".to_string()),
        ("EXISTING_KEY".to_string(), "should-not-overwrite".to_string()),
    ]));
    prefixed_card.files = Some(vec![RegistryItemFile {
        path: "ui/prefixed-card.rs".to_string(),
        content: Some(
            r#"const CARD_LABEL: &str = "Card Title";

pub fn card_classes(extra: &str) -> String {
    cn(&["flex items-center hover:bg-muted -mt-4 **:data-[slot$=-item]:focus:bg-foreground/10", extra])
}
"#
            .to_string(),
        ),
        item_type: RegistryItemType::RegistryUi,
        target: None,
    }]);

    for item in [&font_item, &prefixed_card] {
        fs::write(
            styles_dir.join(format!("{}.json", item.name)),
            serde_json::to_string_pretty(item).unwrap(),
        )
        .unwrap();
    }

    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());

    let mut cfg = ComponentsJson::default();
    cfg.tailwind.css = "assets/input.css".to_string();
    cfg.tailwind.prefix = Some("tw".to_string());
    fs::write(
        project.path().join("components.json"),
        serde_json::to_string_pretty(&cfg).unwrap(),
    )
    .unwrap();
    fs::create_dir_all(project.path().join("assets")).unwrap();
    fs::write(
        project.path().join("assets/input.css"),
        "@import \"tailwindcss\";\n",
    )
    .unwrap();
    fs::write(
        project.path().join(".env.local"),
        "# Keep existing env comment\nEXISTING_KEY=original-value\n",
    )
    .unwrap();

    let reg_str = reg_dir.path().to_string_lossy().into_owned();
    assert_ok(
        &run_cli(
            project.path(),
            &["add", "prefixed-card", "--registry", &reg_str],
        ),
        "add prefixed-card with font, env_vars, and tw prefix",
    );

    // 1. Font applied to CSS
    let css = fs::read_to_string(project.path().join("assets/input.css")).unwrap();
    assert!(css.contains("https://fonts.googleapis.com/css2?"));
    assert!(css.contains("Inter"));
    assert!(css.contains("--font-sans:"));

    // 2. Env vars appended without overwriting existing keys or comments
    let env_content = fs::read_to_string(project.path().join(".env.local")).unwrap();
    assert!(env_content.contains("# Keep existing env comment"));
    assert!(env_content.contains("EXISTING_KEY=original-value"));
    assert!(!env_content.contains("should-not-overwrite"));
    assert!(env_content.contains("API_KEY=changeme"));

    // 3. Tailwind v4 leading prefix applied to class contexts only; non-class string untouched
    let card_rs =
        fs::read_to_string(project.path().join("src/components/ui/prefixed_card.rs")).unwrap();
    assert!(card_rs.contains(
        "tw:flex tw:items-center tw:hover:bg-muted tw:-mt-4 tw:**:data-[slot$=-item]:focus:bg-foreground/10"
    ));
    assert!(card_rs.contains(r#"const CARD_LABEL: &str = "Card Title";"#));
    syn::parse_file(&card_rs).expect("generated prefixed_card.rs must be valid Rust");
}

#[test]
fn e2e_add_with_rtl_and_icon_library_transforms() {
    let reg_dir = TempDir::new().unwrap();
    let styles_dir = reg_dir.path().join("styles/nova");
    fs::create_dir_all(&styles_dir).unwrap();

    let mut icons = RegistryItem::new("icons", RegistryItemType::RegistryComponent);
    icons.files = Some(vec![RegistryItemFile {
        path: "components/icons.rs".to_string(),
        content: Some(
            r#"use dioxus::prelude::*;
use crate::lib::utils::cn2;

#[derive(Props, Clone, PartialEq, Default)]
pub struct IconProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}
"#
            .to_string(),
        ),
        item_type: RegistryItemType::RegistryComponent,
        target: None,
    }]);

    let mut rtl_card = RegistryItem::new("rtl-card", RegistryItemType::RegistryUi);
    rtl_card.files = Some(vec![RegistryItemFile {
        path: "ui/rtl-card.rs".to_string(),
        content: Some(
            r#"pub fn rtl_card(extra: &str) -> Element {
    rsx! {
        div {
            role: "ml-2",
            class: "ml-2 pr-4 border-l border-ring -translate-x-1/2 space-x-2 cn-rtl-flip {extra}",
            "Keep text-left copy"
        }
    }
}
"#
            .to_string(),
        ),
        item_type: RegistryItemType::RegistryUi,
        target: None,
    }]);

    icons.dependencies = Some(vec!["shadcn-core@0.1".to_string()]);
    for item in [&icons, &rtl_card] {
        fs::write(
            styles_dir.join(format!("{}.json", item.name)),
            serde_json::to_string_pretty(item).unwrap(),
        )
        .unwrap();
    }

    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());

    let mut cfg = ComponentsJson {
        rtl: true,
        icon_library: Some("tabler".to_string()),
        ..Default::default()
    };
    cfg.tailwind.prefix = Some("tw".to_string());
    fs::write(
        project.path().join("components.json"),
        serde_json::to_string_pretty(&cfg).unwrap(),
    )
    .unwrap();
    fs::create_dir_all(project.path().join("assets")).unwrap();
    fs::write(
        project.path().join("assets/input.css"),
        "@import \"tailwindcss\";\n",
    )
    .unwrap();

    let reg_str = reg_dir.path().to_string_lossy().into_owned();
    assert_ok(
        &run_cli(
            project.path(),
            &["add", "icons", "rtl-card", "--registry", &reg_str],
        ),
        "add icons and rtl-card with rtl + tabler + tw prefix",
    );

    let icons_rs = fs::read_to_string(project.path().join("src/components/icons.rs")).unwrap();
    assert!(icons_rs.contains("// shadcn-dioxus-icon-library: tabler"));
    assert!(icons_rs.contains("pub fn ArrowDown(props: IconProps) -> Element"));
    assert!(icons_rs.contains("pub fn ArrowUpRight(props: IconProps) -> Element"));
    assert!(icons_rs.contains("pub fn ChevronRight(props: IconProps) -> Element"));
    assert!(icons_rs.contains("pub fn Underline(props: IconProps) -> Element"));
    assert!(icons_rs.contains(r#"cn2("tw:shrink-0", props.class.as_deref())"#));
    assert!(!icons_rs.contains("size-4"));
    assert!(icons_rs.contains(r#"t == "cn-rtl-flip""#));
    assert!(icons_rs.contains("tw:shrink-0 tw:rtl:rotate-180"));
    assert!(!icons_rs.contains("shadcn_core"));
    syn::parse_file(&icons_rs).expect("transformed tabler icons.rs must be valid Rust");

    let cargo_toml = fs::read_to_string(project.path().join("Cargo.toml")).unwrap();
    assert!(
        !cargo_toml.contains("shadcn-core"),
        "non-lucide tabler icon pack must omit shadcn-core from Cargo.toml:\n{cargo_toml}"
    );

    let card_rs = fs::read_to_string(project.path().join("src/components/ui/rtl_card.rs")).unwrap();
    assert!(card_rs.contains(
        r#"class: "tw:ms-2 tw:pe-4 tw:border-s tw:border-ring tw:-translate-x-1/2 tw:rtl:translate-x-1/2 tw:space-x-2 tw:rtl:space-x-reverse tw:rtl:rotate-180 {extra}","#
    ));
    assert!(card_rs.contains(r#"role: "ml-2","#));
    assert!(card_rs.contains(r#""Keep text-left copy""#));
    syn::parse_file(&card_rs).expect("transformed rtl_card.rs must be valid Rust");
}

#[test]
fn e2e_migrate_icons_base_color_and_rtl() {
    let project = TempDir::new().unwrap();

    // 1. migrate --list
    let list_out = assert_ok(&run_cli(project.path(), &["migrate", "--list"]), "migrate --list");
    assert!(list_out.contains("icons"));
    assert!(list_out.contains("base-color"));
    assert!(list_out.contains("rtl"));

    // Initialize project with default neutral base-color and base CSS
    assert_ok(
        &run_cli(project.path(), &["init", "-y", "--defaults"]),
        "init for migrate tests",
    );

    // 2. migrate icons --to phosphor
    let icons_path = project.path().join("src/components/icons.rs");
    fs::create_dir_all(icons_path.parent().unwrap()).unwrap();
    fs::write(
        &icons_path,
        r#"use dioxus::prelude::*;
use crate::lib::utils::cn2;

#[derive(Props, Clone, PartialEq, Default)]
pub struct IconProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}
"#,
    )
    .unwrap();

    assert_ok(
        &run_cli(project.path(), &["migrate", "icons", "--to", "phosphor"]),
        "migrate icons to phosphor",
    );
    let icons_after = fs::read_to_string(&icons_path).unwrap();
    assert!(icons_after.contains("// shadcn-dioxus-icon-library: phosphor"));
    assert!(icons_after.contains("view_box: \"0 0 256 256\""));
    syn::parse_file(&icons_after).expect("migrated phosphor icons.rs must parse cleanly");

    let cfg_after_icons: ComponentsJson =
        serde_json::from_str(&fs::read_to_string(project.path().join("components.json")).unwrap())
            .unwrap();
    assert_eq!(cfg_after_icons.icon_library.as_deref(), Some("phosphor"));

    // 3. migrate base-color --to zinc while preserving user-customized --primary and @theme inline
    let css_path = project.path().join("assets/input.css");
    let orig_css = fs::read_to_string(&css_path).unwrap();
    let custom_primary = "oklch(0.5 0.25 140)";
    let custom_theme_primary = "oklch(0.45 0.18 200)";
    let custom_theme_brand = "oklch(0.62 0.21 25)";
    let customized_css = orig_css
        .replacen(
            "--primary: oklch(0.205 0 0);",
            &format!("--primary: {custom_primary};"),
            1,
        )
        .replacen(
            "--color-primary: var(--primary);",
            &format!("--color-primary: {custom_theme_primary};"),
            1,
        )
        .replacen(
            "@theme inline {\n",
            &format!("@theme inline {{\n  --color-brand: {custom_theme_brand};\n"),
            1,
        );
    assert_ne!(orig_css, customized_css, "must customize --primary and @theme inline");
    assert!(
        customized_css.contains(&format!("--color-primary: {custom_theme_primary};")),
        "must customize --color-primary inside @theme inline"
    );
    assert!(
        customized_css.contains(&format!("--color-brand: {custom_theme_brand};")),
        "must add --color-brand inside @theme inline"
    );
    fs::write(&css_path, &customized_css).unwrap();

    let base_color_out = assert_ok(
        &run_cli(project.path(), &["migrate", "base-color", "--to", "zinc"]),
        "migrate base-color to zinc",
    );
    assert!(
        base_color_out.contains("--primary"),
        "expected warning mentioning customized --primary:\n{base_color_out}"
    );
    let css_after = fs::read_to_string(&css_path).unwrap();
    assert!(
        css_after.contains(&format!("--primary: {custom_primary};")),
        "user-customized --primary must be preserved"
    );
    assert!(
        css_after.contains(&format!("--color-primary: {custom_theme_primary};")),
        "user-customized --color-primary in @theme inline must be preserved untouched"
    );
    assert!(
        css_after.contains(&format!("--color-brand: {custom_theme_brand};")),
        "user-customized --color-brand in @theme inline must be preserved untouched"
    );
    assert!(
        css_after.contains("--foreground: oklch(0.141 0.005 285.823);"),
        "non-customized neutral --foreground should migrate to zinc"
    );
    let cfg_after_color: ComponentsJson =
        serde_json::from_str(&fs::read_to_string(project.path().join("components.json")).unwrap())
            .unwrap();
    assert_eq!(cfg_after_color.tailwind.base_color, "zinc");

    // 4. migrate rtl --dry-run then apply (with manual-review warning for sidebar.rs)
    let sidebar_path = project.path().join("src/components/ui/sidebar.rs");
    fs::create_dir_all(sidebar_path.parent().unwrap()).unwrap();
    let sidebar_src = r#"pub fn sidebar_view() -> Element {
    rsx! {
        aside {
            class: "ml-2 pr-4 border-l cn-rtl-flip",
            "Sidebar"
        }
    }
}
"#;
    fs::write(&sidebar_path, sidebar_src).unwrap();

    assert_ok(
        &run_cli(project.path(), &["migrate", "rtl", "--dry-run"]),
        "migrate rtl --dry-run",
    );
    assert_eq!(fs::read_to_string(&sidebar_path).unwrap(), sidebar_src);
    let cfg_after_dry: ComponentsJson =
        serde_json::from_str(&fs::read_to_string(project.path().join("components.json")).unwrap())
            .unwrap();
    assert!(!cfg_after_dry.rtl);

    let rtl_out = assert_ok(&run_cli(project.path(), &["migrate", "rtl"]), "migrate rtl");
    assert!(
        rtl_out.contains("sidebar.rs"),
        "expected manual-review warning for sidebar.rs:\n{rtl_out}"
    );
    let sidebar_after = fs::read_to_string(&sidebar_path).unwrap();
    assert!(sidebar_after.contains(r#"class: "ms-2 pe-4 border-s rtl:rotate-180","#));
    syn::parse_file(&sidebar_after).expect("migrated sidebar.rs must parse cleanly");

    let cfg_after_rtl: ComponentsJson =
        serde_json::from_str(&fs::read_to_string(project.path().join("components.json")).unwrap())
            .unwrap();
    assert!(cfg_after_rtl.rtl);

    // 5. migrate rtl --path . succeeds at project root
    let root_widget_path = project.path().join("src/root_widget.rs");
    fs::write(
        &root_widget_path,
        r#"pub fn root_widget_class() -> &'static str {
    "pl-3 text-left"
}
"#,
    )
    .unwrap();
    assert_ok(
        &run_cli(project.path(), &["migrate", "rtl", "--path", "."]),
        "migrate rtl --path .",
    );
    let root_widget_after = fs::read_to_string(&root_widget_path).unwrap();
    assert!(root_widget_after.contains(r#""ps-3 text-start""#));
    syn::parse_file(&root_widget_after).expect("migrated root_widget.rs must parse cleanly");
}

#[test]
fn e2e_init_templates_web_fullstack_and_native() {
    for (template, expected_cargo_snippet, expect_server_fn, expect_native_bootstrap) in [
        ("web", r#"web = ["dioxus/web"]"#, false, false),
        ("fullstack", r#"server = ["dioxus/server"]"#, true, false),
        (
            "native",
            r#"native = ["dioxus/native", "monoxus/native", "oxidase/native"]"#,
            false,
            true,
        ),
    ] {
        let project = TempDir::new().unwrap();
        assert_ok(
            &run_cli(
                project.path(),
                &["init", "-y", "--defaults", "--template", template],
            ),
            &format!("init --template {template}"),
        );

        let cargo_toml = fs::read_to_string(project.path().join("Cargo.toml")).unwrap();
        assert!(cargo_toml.contains(r#"edition = "2024""#));
        assert!(cargo_toml.contains(r#"0.8.0-alpha.4"#));
        assert!(cargo_toml.contains(r#"tw_merge = "0.1""#));
        assert!(cargo_toml.contains(r#"monoxus = "0.4.2""#));
        assert!(
            cargo_toml.contains(expected_cargo_snippet),
            "template `{template}` Cargo.toml missing `{expected_cargo_snippet}`:\n{cargo_toml}"
        );

        let dioxus_toml = fs::read_to_string(project.path().join("Dioxus.toml")).unwrap();
        assert!(dioxus_toml.contains(r#"tailwind_input = "assets/input.css""#));
        assert!(dioxus_toml.contains(r#"tailwind_output = "assets/tailwind.css""#));

        let main_rs = fs::read_to_string(project.path().join("src/main.rs")).unwrap();
        syn::parse_file(&main_rs)
            .unwrap_or_else(|e| panic!("template `{template}` src/main.rs failed syn parse: {e}"));
        if expect_server_fn {
            assert!(main_rs.contains("#[server]"));
        }
        if expect_native_bootstrap {
            assert!(cargo_toml.contains(r#"oxidase = "0.4.17""#));
            assert!(cargo_toml.contains("[patch.crates-io]"));
            assert!(cargo_toml.contains("spanlane-main-v0.3.16"));
            assert!(!cargo_toml.contains("spanlane/stylo"));
            assert!(main_rs.contains("#[oxidase::main]"));
        } else {
            assert!(!cargo_toml.contains("oxidase"));
            assert!(!cargo_toml.contains("[patch.crates-io]"));
            assert!(!main_rs.contains("#[oxidase::main]"));
        }
    }

    // Existing Cargo.toml and src/main.rs must NOT be overwritten without --force
    let existing_project = TempDir::new().unwrap();
    let custom_cargo = write_demo_cargo_toml(existing_project.path());
    fs::create_dir_all(existing_project.path().join("src")).unwrap();
    let custom_main = "// keep user main.rs intact\nfn main() {}\n";
    fs::write(existing_project.path().join("src/main.rs"), custom_main).unwrap();

    assert_ok(
        &run_cli(
            existing_project.path(),
            &["init", "-y", "--defaults", "--template", "web"],
        ),
        "init --template web without --force preserves existing files",
    );
    let cargo_after = fs::read_to_string(existing_project.path().join("Cargo.toml")).unwrap();
    assert!(cargo_after.contains("# Keep user comment intact"));
    assert!(cargo_after.contains(r#"name = "demo-app""#));
    assert!(!custom_cargo.is_empty());
    let main_after = fs::read_to_string(existing_project.path().join("src/main.rs")).unwrap();
    assert!(
        main_after.contains("// keep user main.rs intact"),
        "expected user comment preserved in src/main.rs:\n{main_after}"
    );
    assert!(
        main_after.contains("fn main() {}"),
        "expected user main() body preserved in src/main.rs:\n{main_after}"
    );
    assert_eq!(
        main_after.matches("mod lib;").count(),
        1,
        "expected exactly one `mod lib;` wired into src/main.rs:\n{main_after}"
    );
    syn::parse_file(&main_after)
        .unwrap_or_else(|e| panic!("updated existing src/main.rs failed syn parse: {e}"));
    assert!(existing_project.path().join("Dioxus.toml").is_file());
}

#[test]
fn e2e_real_registry_manifest_installs_under_src_and_updates_mod_rs() {
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("workspace root");
    let registry_dir = workspace_root.join("crates/registry");
    let manifest_raw = fs::read_to_string(registry_dir.join("registry.json"))
        .expect("read crates/registry/registry.json");
    let manifest: Registry =
        serde_json::from_str(&manifest_raw).expect("parse crates/registry/registry.json");

    // Guard against regression: only `registry:file` items may carry an explicit `target`
    // in `crates/registry/registry.json`; all Rust items must defer to `ResolvedPaths`.
    for item in &manifest.items {
        for file in item.files.as_deref().unwrap_or(&[]) {
            if file.item_type == RegistryItemType::RegistryFile {
                assert!(
                    file.target.is_some(),
                    "registry:file item `{}` must keep an explicit target",
                    item.name
                );
            } else {
                assert!(
                    file.target.is_none(),
                    "non-registry:file item `{}` (`{}`) must omit `target`, found {:?}",
                    item.name,
                    file.path,
                    file.target
                );
            }
        }
    }

    // Materialize xtask-compiled style JSON for real manifest entries (`src/ui/*.rs`, `src/utils.rs`, etc.).
    let compiled_registry = TempDir::new().unwrap();
    let styles_dir = compiled_registry.path().join("styles/nova");
    fs::create_dir_all(&styles_dir).unwrap();

    let selected = ["utils", "icons", "use-mobile", "button", "login-01"];
    let mut catalog_items = Vec::new();
    for name in selected {
        let mut item = manifest
            .items
            .iter()
            .find(|it| it.name == name)
            .unwrap_or_else(|| panic!("expected `{name}` in crates/registry/registry.json"))
            .clone();
        item.schema = Some(REGISTRY_ITEM_SCHEMA_URL.to_string());
        if let Some(files) = &mut item.files {
            for f in files.iter_mut() {
                let raw = fs::read_to_string(registry_dir.join(&f.path))
                    .unwrap_or_else(|e| panic!("failed to read `{}`: {e}", f.path));
                f.content = Some(raw);
            }
        }
        fs::write(
            styles_dir.join(format!("{}.json", item.name)),
            serde_json::to_string_pretty(&item).unwrap(),
        )
        .unwrap();

        let mut stripped = item;
        stripped.schema = None;
        if let Some(files) = &mut stripped.files {
            for f in files.iter_mut() {
                f.content = None;
            }
        }
        catalog_items.push(stripped);
    }

    let style_catalog = Registry {
        schema: Some(REGISTRY_SCHEMA_URL.to_string()),
        name: manifest.name.clone(),
        homepage: manifest.homepage.clone(),
        include: None,
        items: catalog_items,
        pagination: None,
    };
    fs::write(
        styles_dir.join("registry.json"),
        serde_json::to_string_pretty(&style_catalog).unwrap(),
    )
    .unwrap();

    let reg_str = compiled_registry.path().to_string_lossy().into_owned();
    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());

    assert_ok(
        &run_cli(
            project.path(),
            &["init", "-y", "--defaults", "--registry", &reg_str],
        ),
        "init from real manifest style JSON",
    );
    assert_ok(
        &run_cli(
            project.path(),
            &[
                "add",
                "button",
                "use-mobile",
                "icons",
                "login-01",
                "--no-deps-install",
                "--registry",
                &reg_str,
            ],
        ),
        "add from real manifest style JSON",
    );

    // Every Rust artifact must land under `src/` per `ResolvedPaths`.
    assert!(project.path().join("src/lib/utils.rs").is_file());
    assert!(project.path().join("src/components/ui/button.rs").is_file());
    assert!(project.path().join("src/hooks/use_mobile.rs").is_file());
    assert!(project.path().join("src/components/icons.rs").is_file());
    assert!(project.path().join("src/components/login_01.rs").is_file());

    // `mod.rs` declarations must be written across the entire parent chain inside `src/`.
    let lib_mod = fs::read_to_string(project.path().join("src/lib/mod.rs")).unwrap();
    assert!(lib_mod.contains("pub mod utils;"), "src/lib/mod.rs:\n{lib_mod}");

    let ui_mod = fs::read_to_string(project.path().join("src/components/ui/mod.rs")).unwrap();
    assert!(
        ui_mod.contains("pub mod button;"),
        "src/components/ui/mod.rs:\n{ui_mod}"
    );

    let components_mod =
        fs::read_to_string(project.path().join("src/components/mod.rs")).unwrap();
    assert!(
        components_mod.contains("pub mod ui;"),
        "src/components/mod.rs:\n{components_mod}"
    );
    assert!(
        components_mod.contains("pub mod icons;"),
        "src/components/mod.rs:\n{components_mod}"
    );
    assert!(
        components_mod.contains("pub mod login_01;"),
        "src/components/mod.rs:\n{components_mod}"
    );

    let hooks_mod = fs::read_to_string(project.path().join("src/hooks/mod.rs")).unwrap();
    assert!(
        hooks_mod.contains("pub mod use_mobile;"),
        "src/hooks/mod.rs:\n{hooks_mod}"
    );

    // Regression assertions: zero files outside `src/` and zero `src/src/` double prefixes.
    assert!(!project.path().join("components").exists());
    assert!(!project.path().join("lib").exists());
    assert!(!project.path().join("hooks").exists());
    assert!(!project.path().join("src/src").exists());
}

#[test]
fn e2e_offline_init_writes_full_utils_rs() {
    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());

    assert_ok(
        &run_cli(project.path(), &["init", "-y", "--defaults"]),
        "offline init",
    );

    let utils_src = fs::read_to_string(project.path().join("src/lib/utils.rs")).unwrap();
    assert!(utils_src.contains("pub fn cn<"), "missing generic cn: {utils_src}");
    assert!(utils_src.contains("pub fn cn2("), "missing cn2: {utils_src}");
    assert!(
        utils_src.contains("pub fn merge_classes("),
        "missing merge_classes: {utils_src}"
    );
    assert!(
        utils_src.contains("twm-marker-shield-"),
        "missing twm-marker-shield- sentinel: {utils_src}"
    );
    assert!(
        !utils_src.contains("cn-marker-shield-"),
        "must not contain legacy cn-marker-shield- sentinel"
    );
    syn::parse_file(&utils_src).expect("offline utils.rs must parse as valid Rust");
}

#[test]
fn e2e_init_preset_and_base_color_apply_css_vars_and_fonts() {
    // 1. `init --preset` applies theme CSS vars and Google Fonts `@import`.
    let preset_cfg = PresetConfig {
        style: "lyra".to_string(),
        base_color: "zinc".to_string(),
        theme: "rose".to_string(),
        font: "dm-sans".to_string(),
        font_heading: "playfair-display".to_string(),
        ..PresetConfig::default()
    };
    let code = encode_preset(&preset_cfg);

    let preset_project = TempDir::new().unwrap();
    assert_ok(
        &run_cli(preset_project.path(), &["init", "-y", "--preset", &code]),
        "init --preset",
    );
    let preset_css = fs::read_to_string(preset_project.path().join("assets/input.css")).unwrap();
    assert!(
        preset_css.contains("https://fonts.googleapis.com/css2?"),
        "expected Google Fonts @import in preset CSS:\n{preset_css}"
    );
    assert!(
        preset_css.contains("DM+Sans") && preset_css.contains("Playfair+Display"),
        "expected DM Sans and Playfair Display in Google Fonts @import:\n{preset_css}"
    );
    assert!(
        preset_css.contains("--font-sans:"),
        "expected --font-sans in preset CSS"
    );
    let rose_theme = shadcn_dioxus_schema::find_theme("rose").unwrap();
    let rose_primary = rose_theme
        .light
        .iter()
        .find(|&&(k, _)| k == "primary")
        .unwrap()
        .1;
    assert!(
        preset_css.contains(&format!("--primary: {rose_primary};")),
        "expected rose primary token `{rose_primary}` in preset CSS"
    );

    // 2. `init --base-color zinc` applies zinc CSS vars.
    let zinc_project = TempDir::new().unwrap();
    assert_ok(
        &run_cli(zinc_project.path(), &["init", "-y", "--base-color", "zinc"]),
        "init --base-color zinc",
    );
    let zinc_css = fs::read_to_string(zinc_project.path().join("assets/input.css")).unwrap();
    let zinc_theme = shadcn_dioxus_schema::find_theme("zinc").unwrap();
    let zinc_foreground = zinc_theme
        .light
        .iter()
        .find(|&&(k, _)| k == "foreground")
        .unwrap()
        .1;
    assert!(
        zinc_css.contains(&format!("--foreground: {zinc_foreground};")),
        "expected zinc foreground token `{zinc_foreground}` in CSS"
    );
}

#[test]
fn e2e_init_with_src_lib_rs_defaults_utils_alias_without_e0761() {
    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());
    fs::create_dir_all(project.path().join("src")).unwrap();
    fs::write(
        project.path().join("src/lib.rs"),
        "//! Library crate root.\n#![forbid(unsafe_code)]\n\npub fn hello() {}\n",
    )
    .unwrap();

    assert_ok(
        &run_cli(project.path(), &["init", "-y", "--defaults"]),
        "init in crate with src/lib.rs",
    );

    let cfg: ComponentsJson =
        serde_json::from_str(&fs::read_to_string(project.path().join("components.json")).unwrap())
            .unwrap();
    assert_eq!(cfg.aliases.utils, "crate::utils");
    assert!(project.path().join("src/utils.rs").is_file());
    assert!(!project.path().join("src/lib/utils.rs").exists());

    let lib_rs = fs::read_to_string(project.path().join("src/lib.rs")).unwrap();
    assert!(
        lib_rs.contains("pub mod utils;"),
        "expected `pub mod utils;` in src/lib.rs:\n{lib_rs}"
    );
    assert!(
        !lib_rs.contains("pub mod lib;"),
        "must not emit `pub mod lib;` (E0761):\n{lib_rs}"
    );
    syn::parse_file(&lib_rs).expect("src/lib.rs must parse as valid Rust");
}

#[test]
fn e2e_init_existing_css_merges_tailwind_tokens_and_guards_template_css_collision() {
    // 1. Existing `dx new`-style `assets/main.css` merges SHADCN_BASE_CSS while preserving user rules.
    let project = TempDir::new().unwrap();
    fs::create_dir_all(project.path().join("assets")).unwrap();
    let user_css = "/* custom dx new styles */\nbody {\n    background-color: #0f1116;\n    color: #ffffff;\n}\n";
    fs::write(project.path().join("assets/main.css"), user_css).unwrap();

    assert_ok(
        &run_cli(
            project.path(),
            &["init", "-y", "--css", "assets/main.css"],
        ),
        "init --css assets/main.css on existing file",
    );

    let merged = fs::read_to_string(project.path().join("assets/main.css")).unwrap();
    assert!(
        merged.contains(r#"@import "tailwindcss";"#),
        "expected @import tailwindcss in merged CSS"
    );
    assert!(
        merged.contains("@custom-variant dark"),
        "expected @custom-variant in merged CSS"
    );
    assert!(merged.contains(":root {"), "expected :root tokens in merged CSS");
    assert!(
        merged.contains("background-color: #0f1116;"),
        "expected existing user CSS rules preserved in merged CSS"
    );
    assert!(
        merged.contains("/* custom dx new styles */"),
        "expected existing user CSS comment preserved"
    );

    // 2. `init -t web --css assets/tailwind.css` rejects colliding input/output CSS path.
    let colliding = TempDir::new().unwrap();
    let out = run_cli(
        colliding.path(),
        &["init", "-y", "-t", "web", "--css", "assets/tailwind.css"],
    );
    assert!(
        !out.status.success(),
        "expected init -t web --css assets/tailwind.css to fail"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("assets/tailwind.css"),
        "expected clear collision error in stderr, got:\n{stderr}"
    );
}

#[test]
fn e2e_init_preset_url_applies_registry_base_before_sibling_components() {
    let reg_dir = TempDir::new().unwrap();
    let lyra_dir = reg_dir.path().join("styles/lyra");
    fs::create_dir_all(&lyra_dir).unwrap();

    // `utils` and `button` only exist under `styles/lyra/` (NOT `styles/nova/`),
    // proving `RegistryBase` `config.style = "lyra"` is applied BEFORE fetching sibling components.
    let mut utils = RegistryItem::new("utils", RegistryItemType::RegistryLib);
    utils.files = Some(vec![RegistryItemFile {
        path: "lib/utils.rs".to_string(),
        content: Some(include_str!("../assets/utils.rs").to_string()),
        item_type: RegistryItemType::RegistryLib,
        target: None,
    }]);
    fs::write(
        lyra_dir.join("utils.json"),
        serde_json::to_string_pretty(&utils).unwrap(),
    )
    .unwrap();

    let mut button = RegistryItem::new("button", RegistryItemType::RegistryUi);
    button.registry_dependencies = Some(vec!["utils".to_string()]);
    button.files = Some(vec![RegistryItemFile {
        path: "ui/button.rs".to_string(),
        content: Some(
            r#"use crate::lib::utils::cn;

pub fn button_class() -> String {
    cn(&["ml-2 text-left cn-rtl-flip"])
}
"#
            .to_string(),
        ),
        item_type: RegistryItemType::RegistryUi,
        target: None,
    }]);
    fs::write(
        lyra_dir.join("button.json"),
        serde_json::to_string_pretty(&button).unwrap(),
    )
    .unwrap();

    // Build a `RegistryBase` preset JSON with `style = "lyra"`, `rtl = true`, `meta.preset`, and custom `cssVars`.
    let preset_cfg = PresetConfig {
        style: "lyra".to_string(),
        base_color: "stone".to_string(),
        theme: "emerald".to_string(),
        font: "jetbrains-mono".to_string(),
        font_heading: "inherit".to_string(),
        icon_library: "tabler".to_string(),
        menu_color: "inverted".to_string(),
        menu_accent: "bold".to_string(),
        ..PresetConfig::default()
    };
    let preset_code = encode_preset(&preset_cfg);

    let mut base_item = RegistryItem::new("lyra", RegistryItemType::RegistryBase);
    base_item.config = Some(serde_json::json!({
        "style": "lyra",
        "tailwind": {
            "baseColor": "stone",
            "cssVariables": true
        },
        "iconLibrary": "tabler",
        "menuColor": "inverted",
        "menuAccent": "bold",
        "rtl": true
    }));
    base_item.meta = Some(BTreeMap::from([(
        "preset".to_string(),
        serde_json::json!(preset_code),
    )]));
    base_item.css_vars = Some(RegistryItemCssVars {
        theme: None,
        light: Some(BTreeMap::from([(
            "primary".to_string(),
            "oklch(0.55 0.22 150)".to_string(),
        )])),
        dark: None,
    });
    base_item.dependencies = Some(vec!["monoxus@0.4.2".to_string(), "tw_merge@0.1".to_string()]);
    base_item.registry_dependencies = Some(vec!["utils".to_string()]);

    let base_path = reg_dir.path().join("preset-base.json");
    fs::write(&base_path, serde_json::to_string_pretty(&base_item).unwrap()).unwrap();
    let base_uri = format!("file://{}?preset={}", base_path.display(), preset_code);

    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());
    let reg_str = reg_dir.path().to_string_lossy().into_owned();

    assert_ok(
        &run_cli(
            project.path(),
            &["init", "-y", "--registry", &reg_str, &base_uri, "button"],
        ),
        "init <preset-url> button",
    );

    // 1. components.json reflects RegistryBase config (including rtl = true).
    let cfg: ComponentsJson =
        serde_json::from_str(&fs::read_to_string(project.path().join("components.json")).unwrap())
            .unwrap();
    assert_eq!(cfg.style, "lyra");
    assert_eq!(cfg.tailwind.base_color, "stone");
    assert_eq!(cfg.icon_library.as_deref(), Some("tabler"));
    assert_eq!(cfg.menu_color, MenuColor::Inverted);
    assert_eq!(cfg.menu_accent, MenuAccent::Bold);
    assert!(cfg.rtl, "expected rtl = true from RegistryBase config");

    // 2. CSS vars overwritten and Google Fonts @import written from meta.preset.
    let css = fs::read_to_string(project.path().join("assets/input.css")).unwrap();
    assert!(
        css.contains("--primary: oklch(0.55 0.22 150);"),
        "expected RegistryBase CSS vars overwritten:\n{css}"
    );
    assert!(
        css.contains("JetBrains+Mono"),
        "expected Google Fonts @import for JetBrains Mono:\n{css}"
    );

    // 3. Sibling `button` was fetched from `styles/lyra/button.json` AND transformed with `rtl = true`.
    let btn_src = fs::read_to_string(project.path().join("src/components/ui/button.rs")).unwrap();
    assert!(
        btn_src.contains("ms-2") && btn_src.contains("text-start") && btn_src.contains("rtl:rotate-180"),
        "expected button transformed with RTL from RegistryBase:\n{btn_src}"
    );
}

#[test]
fn e2e_add_writes_wasm32_cargo_dependencies_with_features() {
    let reg_dir = TempDir::new().unwrap();
    let styles_dir = reg_dir.path().join("styles/nova");
    fs::create_dir_all(&styles_dir).unwrap();

    let mut utils = RegistryItem::new("utils", RegistryItemType::RegistryLib);
    utils.files = Some(vec![RegistryItemFile {
        path: "lib/utils.rs".to_string(),
        content: Some(include_str!("../assets/utils.rs").to_string()),
        item_type: RegistryItemType::RegistryLib,
        target: None,
    }]);
    fs::write(
        styles_dir.join("utils.json"),
        serde_json::to_string_pretty(&utils).unwrap(),
    )
    .unwrap();

    let mut use_mobile = RegistryItem::new("use-mobile", RegistryItemType::RegistryHook);
    use_mobile.dependencies = Some(vec!["web-sys@0.3".to_string()]);
    use_mobile.cargo_dependencies = Some(vec![CargoDependency {
        name: "web-sys".to_string(),
        version: "0.3".to_string(),
        features: vec!["Window".to_string(), "MediaQueryList".to_string()],
        default_features: None,
        target: Some(r#"cfg(target_arch = "wasm32")"#.to_string()),
    }]);
    use_mobile.files = Some(vec![RegistryItemFile {
        path: "hooks/use_mobile.rs".to_string(),
        content: Some("pub fn use_is_mobile() -> bool { false }\n".to_string()),
        item_type: RegistryItemType::RegistryHook,
        target: None,
    }]);
    fs::write(
        styles_dir.join("use-mobile.json"),
        serde_json::to_string_pretty(&use_mobile).unwrap(),
    )
    .unwrap();

    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());
    let reg_str = reg_dir.path().to_string_lossy().into_owned();

    assert_ok(
        &run_cli(
            project.path(),
            &["init", "-y", "--defaults", "--registry", &reg_str],
        ),
        "init before cargoDependencies add",
    );
    assert_ok(
        &run_cli(
            project.path(),
            &["add", "use-mobile", "--registry", &reg_str],
        ),
        "add use-mobile with cargoDependencies",
    );

    let cargo_toml = fs::read_to_string(project.path().join("Cargo.toml")).unwrap();
    assert!(
        cargo_toml.contains(r#"[target.'cfg(target_arch = "wasm32")'.dependencies]"#),
        "expected wasm32 target dependencies section in Cargo.toml:\n{cargo_toml}"
    );
    assert!(
        cargo_toml.contains("web-sys")
            && cargo_toml.contains("\"Window\"")
            && cargo_toml.contains("\"MediaQueryList\""),
        "expected web-sys with Window & MediaQueryList features in Cargo.toml:\n{cargo_toml}"
    );
}

#[test]
fn e2e_update_installs_newly_added_transitive_registry_dependencies() {
    let reg_dir = TempDir::new().unwrap();
    let styles_dir = reg_dir.path().join("styles/nova");
    fs::create_dir_all(&styles_dir).unwrap();

    let mut utils = RegistryItem::new("utils", RegistryItemType::RegistryLib);
    utils.files = Some(vec![RegistryItemFile {
        path: "lib/utils.rs".to_string(),
        content: Some(include_str!("../assets/utils.rs").to_string()),
        item_type: RegistryItemType::RegistryLib,
        target: None,
    }]);

    let mut card = RegistryItem::new("card", RegistryItemType::RegistryUi);
    card.files = Some(vec![RegistryItemFile {
        path: "ui/card.rs".to_string(),
        content: Some("pub fn card_v1() -> &'static str { \"v1\" }\n".to_string()),
        item_type: RegistryItemType::RegistryUi,
        target: None,
    }]);

    for item in [&utils, &card] {
        fs::write(
            styles_dir.join(format!("{}.json", item.name)),
            serde_json::to_string_pretty(item).unwrap(),
        )
        .unwrap();
    }
    let catalog_v1 = Registry {
        schema: None,
        name: "update-test".to_string(),
        homepage: DEFAULT_SITE_ORIGIN.to_string(),
        include: None,
        items: vec![utils.clone(), card.clone()],
        pagination: None,
    };
    fs::write(
        styles_dir.join("registry.json"),
        serde_json::to_string_pretty(&catalog_v1).unwrap(),
    )
    .unwrap();

    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());
    let reg_str = reg_dir.path().to_string_lossy().into_owned();

    assert_ok(
        &run_cli(
            project.path(),
            &["init", "-y", "--defaults", "--registry", &reg_str],
        ),
        "init before update transitive dep test",
    );
    assert_ok(
        &run_cli(project.path(), &["add", "card", "--registry", &reg_str]),
        "add card v1",
    );
    assert!(!project.path().join("src/components/ui/badge.rs").exists());

    // Now upgrade registry: `card` gains a new transitive `registryDependency` `badge`.
    let mut badge = RegistryItem::new("badge", RegistryItemType::RegistryUi);
    badge.files = Some(vec![RegistryItemFile {
        path: "ui/badge.rs".to_string(),
        content: Some("pub fn badge() -> &'static str { \"badge\" }\n".to_string()),
        item_type: RegistryItemType::RegistryUi,
        target: None,
    }]);
    card.registry_dependencies = Some(vec!["badge".to_string()]);
    card.files = Some(vec![RegistryItemFile {
        path: "ui/card.rs".to_string(),
        content: Some("pub fn card_v2() -> &'static str { \"v2\" }\n".to_string()),
        item_type: RegistryItemType::RegistryUi,
        target: None,
    }]);
    for item in [&card, &badge] {
        fs::write(
            styles_dir.join(format!("{}.json", item.name)),
            serde_json::to_string_pretty(item).unwrap(),
        )
        .unwrap();
    }
    let catalog_v2 = Registry {
        schema: None,
        name: "update-test".to_string(),
        homepage: DEFAULT_SITE_ORIGIN.to_string(),
        include: None,
        items: vec![utils, card, badge],
        pagination: None,
    };
    fs::write(
        styles_dir.join("registry.json"),
        serde_json::to_string_pretty(&catalog_v2).unwrap(),
    )
    .unwrap();

    assert_ok(
        &run_cli(project.path(), &["update", "--registry", &reg_str]),
        "update installs newly added transitive badge",
    );
    assert!(
        project.path().join("src/components/ui/badge.rs").is_file(),
        "expected newly added transitive registryDependency `badge.rs` to be created on update"
    );
    let card_after = fs::read_to_string(project.path().join("src/components/ui/card.rs")).unwrap();
    assert!(card_after.contains("card_v2"));
}

#[test]
fn e2e_diff_no_arg_detects_newly_added_file_create() {
    let reg_dir = TempDir::new().unwrap();
    let styles_dir = reg_dir.path().join("styles/nova");
    fs::create_dir_all(&styles_dir).unwrap();

    let mut utils = RegistryItem::new("utils", RegistryItemType::RegistryLib);
    utils.files = Some(vec![RegistryItemFile {
        path: "lib/utils.rs".to_string(),
        content: Some(include_str!("../assets/utils.rs").to_string()),
        item_type: RegistryItemType::RegistryLib,
        target: None,
    }]);

    // Multi-file item where file 1 exists on disk and file 2 is newly added in the registry.
    let mut widget = RegistryItem::new("widget", RegistryItemType::RegistryUi);
    widget.files = Some(vec![
        RegistryItemFile {
            path: "ui/widget.rs".to_string(),
            content: Some("pub fn widget() {}\n".to_string()),
            item_type: RegistryItemType::RegistryUi,
            target: None,
        },
        RegistryItemFile {
            path: "ui/widget_extra.rs".to_string(),
            content: Some("pub fn widget_extra() {}\n".to_string()),
            item_type: RegistryItemType::RegistryUi,
            target: None,
        },
    ]);

    for item in [&utils, &widget] {
        fs::write(
            styles_dir.join(format!("{}.json", item.name)),
            serde_json::to_string_pretty(item).unwrap(),
        )
        .unwrap();
    }
    let catalog = Registry {
        schema: None,
        name: "diff-test".to_string(),
        homepage: DEFAULT_SITE_ORIGIN.to_string(),
        include: None,
        items: vec![utils, widget],
        pagination: None,
    };
    fs::write(
        styles_dir.join("registry.json"),
        serde_json::to_string_pretty(&catalog).unwrap(),
    )
    .unwrap();

    let project = TempDir::new().unwrap();
    write_demo_cargo_toml(project.path());
    let reg_str = reg_dir.path().to_string_lossy().into_owned();

    assert_ok(
        &run_cli(
            project.path(),
            &["init", "-y", "--defaults", "--registry", &reg_str],
        ),
        "init before diff create test",
    );
    assert_ok(
        &run_cli(project.path(), &["add", "widget", "--registry", &reg_str]),
        "add widget",
    );

    // Delete the second file to simulate a newly added upstream file (`FileAction::Create`).
    fs::remove_file(project.path().join("src/components/ui/widget_extra.rs")).unwrap();

    let diff_out = assert_ok(
        &run_cli(project.path(), &["diff", "--registry", &reg_str]),
        "diff no-arg scan detects missing new file",
    );
    assert!(
        diff_out.contains("widget"),
        "expected `diff` no-arg scan to report `widget` when a new file is missing:\n{diff_out}"
    );
}
