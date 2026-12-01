#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use shadcn_dioxus_cli::transformers::TRANSLUCENT_CLASSES;
use shadcn_dioxus_schema::{
    ComponentsJson, CssValue, MenuColor, Registry, RegistryItem, RegistryItemCssVars,
    RegistryItemFile, RegistryItemType, SearchResults,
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
monoxus = { version = "0.2.3", features = ["native"] }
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
        content: Some(
            r#"pub fn cn(classes: &[&str]) -> String {
    tw_merge::merge::tw_merge_slice(classes)
}
"#
            .to_string(),
        ),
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
    separator.dependencies = Some(vec!["monoxus@0.2.3".to_string(), "lucide-dioxus@0.1".to_string()]);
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
    button_group.dependencies = Some(vec!["monoxus@0.2.3".to_string()]);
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
    assert_eq!(info_json["monoxusVersion"], "0.2.3");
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
