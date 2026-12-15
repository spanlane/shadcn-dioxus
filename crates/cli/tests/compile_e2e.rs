#![forbid(unsafe_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_shadcn-dioxus");
const COMPILE_E2E_TARGET_DIR: &str = "/Volumes/CargoTargets/shadcn-dioxus-compile-e2e";

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn compiled_registry_dir() -> PathBuf {
    let dir = workspace_root().join("site/public/r");
    assert!(
        dir.join("styles/nova/button.json").is_file(),
        "compiled registry not found at `{}` — run `cargo run -p xtask -- build-registry` first",
        dir.display()
    );
    dir
}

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

fn run_cargo_check(project_dir: &Path, target: Option<&str>, label: &str) {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(project_dir)
        .env("CARGO_TARGET_DIR", COMPILE_E2E_TARGET_DIR)
        .env("CARGO_PROFILE_DEV_DEBUG", "0")
        .arg("check");
    if let Some(triple) = target {
        cmd.args(["--target", triple]);
    }
    let output = cmd.output().expect("failed to execute cargo check");
    assert_ok(&output, label);
}

#[test]
#[ignore = "invokes real cargo check (host + wasm32); run with --ignored --nocapture"]
fn compile_e2e_init_template_web_and_add_complex_components_host_and_wasm32() {
    let registry_dir = compiled_registry_dir();
    let reg_str = registry_dir.to_string_lossy().into_owned();

    let project = TempDir::new().unwrap();
    assert_ok(
        &run_cli(project.path(), &["init", "-y", "-t", "web"]),
        "init -y -t web",
    );

    assert_ok(
        &run_cli(
            project.path(),
            &[
                "add",
                "--registry",
                &reg_str,
                "button",
                "alert",
                "card",
                "combobox",
                "navigation-menu",
                "sidebar",
                "toast",
                "chart",
                "data-table",
                "sidebar-01",
                "dashboard-01",
            ],
        ),
        "add complex components + blocks",
    );

    let cargo_toml = fs::read_to_string(project.path().join("Cargo.toml")).unwrap();
    assert!(
        cargo_toml.contains(r#"[target.'cfg(target_arch = "wasm32")'.dependencies]"#),
        "expected wasm32 target dependencies table in Cargo.toml:\n{cargo_toml}"
    );
    assert!(
        cargo_toml.contains("web-sys") && cargo_toml.contains("features = ["),
        "expected web-sys with features in Cargo.toml:\n{cargo_toml}"
    );
    assert!(
        cargo_toml.contains("wasm-bindgen"),
        "expected wasm-bindgen in Cargo.toml:\n{cargo_toml}"
    );

    let main_rs = fs::read_to_string(project.path().join("src/main.rs")).unwrap();
    assert!(main_rs.contains("mod components;"), "src/main.rs:\n{main_rs}");
    assert!(main_rs.contains("mod lib;"), "src/main.rs:\n{main_rs}");
    assert!(main_rs.contains("mod hooks;"), "src/main.rs:\n{main_rs}");

    run_cargo_check(project.path(), None, "cargo check (host) web template");
    run_cargo_check(
        project.path(),
        Some("wasm32-unknown-unknown"),
        "cargo check (wasm32-unknown-unknown) web template",
    );
}

#[test]
#[ignore = "invokes real cargo check (host + wasm32); run with --ignored --nocapture"]
fn compile_e2e_fresh_dx_new_plain_init_and_add_host_and_wasm32() {
    let registry_dir = compiled_registry_dir();
    let reg_str = registry_dir.to_string_lossy().into_owned();

    let project = TempDir::new().unwrap();
    fs::write(
        project.path().join("Cargo.toml"),
        r#"[package]
name = "dx-new-app"
version = "0.1.0"
edition = "2024"

[dependencies]
dioxus = { version = "0.8.0-alpha.4", features = ["web"] }
"#,
    )
    .unwrap();
    fs::create_dir_all(project.path().join("src")).unwrap();
    fs::write(
        project.path().join("src/main.rs"),
        r#"use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! { "hi" }
}
"#,
    )
    .unwrap();
    fs::create_dir_all(project.path().join("assets")).unwrap();
    fs::write(
        project.path().join("assets/main.css"),
        ".custom { color: red; }\n",
    )
    .unwrap();

    assert_ok(
        &run_cli(
            project.path(),
            &["init", "-y", "--css", "assets/main.css"],
        ),
        "plain init on dx-new project",
    );
    assert_ok(
        &run_cli(
            project.path(),
            &["add", "--registry", &reg_str, "sidebar", "toast", "combobox"],
        ),
        "add sidebar toast combobox",
    );

    let main_css = fs::read_to_string(project.path().join("assets/main.css")).unwrap();
    assert!(
        main_css.contains(".custom { color: red; }"),
        "expected user CSS preserved in assets/main.css"
    );
    assert!(
        main_css.contains(r#"@import "tailwindcss";"#),
        "expected @import tailwindcss in assets/main.css"
    );
    assert!(
        main_css.contains("@custom-variant"),
        "expected @custom-variant in assets/main.css"
    );

    let main_rs = fs::read_to_string(project.path().join("src/main.rs")).unwrap();
    assert!(main_rs.contains("mod lib;"), "src/main.rs:\n{main_rs}");
    assert!(
        main_rs.contains("mod components;"),
        "src/main.rs:\n{main_rs}"
    );
    assert!(main_rs.contains("mod hooks;"), "src/main.rs:\n{main_rs}");

    // `toast` must NOT leak test-only deps (`date_field.rs`, `slider.rs`, `sonner.rs`).
    assert!(!project.path().join("src/components/ui/date_field.rs").exists());
    assert!(!project.path().join("src/components/ui/slider.rs").exists());
    assert!(!project.path().join("src/components/ui/sonner.rs").exists());

    run_cargo_check(project.path(), None, "cargo check (host) dx-new project");
    run_cargo_check(
        project.path(),
        Some("wasm32-unknown-unknown"),
        "cargo check (wasm32-unknown-unknown) dx-new project",
    );
}

#[test]
#[ignore = "invokes real cargo check (host); run with --ignored --nocapture"]
fn compile_e2e_library_crate_with_src_lib_rs_avoids_e0761() {
    let registry_dir = compiled_registry_dir();
    let reg_str = registry_dir.to_string_lossy().into_owned();

    let project = TempDir::new().unwrap();
    fs::write(
        project.path().join("Cargo.toml"),
        r#"[package]
name = "demo-lib-crate"
version = "0.1.0"
edition = "2024"

[dependencies]
dioxus = "0.8.0-alpha.4"
"#,
    )
    .unwrap();
    fs::create_dir_all(project.path().join("src")).unwrap();
    fs::write(project.path().join("src/lib.rs"), "#![allow(unused)]\n").unwrap();

    assert_ok(
        &run_cli(project.path(), &["init", "-y"]),
        "init in library crate",
    );
    assert_ok(
        &run_cli(
            project.path(),
            &["add", "--registry", &reg_str, "button", "alert"],
        ),
        "add button alert in library crate",
    );

    assert!(project.path().join("src/utils.rs").is_file());
    assert!(!project.path().join("src/lib/mod.rs").exists());

    let lib_rs = fs::read_to_string(project.path().join("src/lib.rs")).unwrap();
    let attr_pos = lib_rs
        .find("#![allow(unused)]")
        .expect("expected #![allow(unused)] preserved");
    let utils_pos = lib_rs
        .find("pub mod utils;")
        .expect("expected pub mod utils; in src/lib.rs");
    let components_pos = lib_rs
        .find("pub mod components;")
        .expect("expected pub mod components; in src/lib.rs");
    assert!(
        utils_pos > attr_pos && components_pos > attr_pos,
        "expected pub mod declarations after #![allow(unused)] in src/lib.rs:\n{lib_rs}"
    );

    run_cargo_check(project.path(), None, "cargo check (host) library crate");
}

#[test]
#[ignore = "invokes real cargo check (host + wasm32); run with --ignored --nocapture"]
fn compile_e2e_copy_paste_compound_namespace_under_deny_non_snake_case() {
    let registry_dir = compiled_registry_dir();
    let reg_str = registry_dir.to_string_lossy().into_owned();

    let project = TempDir::new().unwrap();
    assert_ok(
        &run_cli(project.path(), &["init", "-y", "-t", "web"]),
        "init -y -t web for namespace e2e",
    );
    assert_ok(
        &run_cli(project.path(), &["add", "--registry", &reg_str, "accordion"]),
        "add accordion for namespace e2e",
    );

    let ui_mod = fs::read_to_string(project.path().join("src/components/ui/mod.rs")).unwrap();
    assert!(
        ui_mod.contains("#[allow(non_snake_case)] pub use accordion as Accordion;"),
        "expected PascalCase namespace alias in src/components/ui/mod.rs:\n{ui_mod}"
    );

    fs::write(
        project.path().join("src/main.rs"),
        r#"#![deny(non_snake_case)]

mod components;
mod lib;

use dioxus::prelude::*;
use crate::components::ui::Accordion;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        Accordion::Root {
            Accordion::Item {
                value: "item-1",
                Accordion::Trigger { "Is it accessible?" }
                Accordion::Content { "Yes. It adheres to the WAI-ARIA design pattern." }
            }
        }
    }
}
"#,
    )
    .unwrap();

    run_cargo_check(
        project.path(),
        None,
        "cargo check (host) copy-paste Accordion::Root under #![deny(non_snake_case)]",
    );
    run_cargo_check(
        project.path(),
        Some("wasm32-unknown-unknown"),
        "cargo check (wasm32) copy-paste Accordion::Root under #![deny(non_snake_case)]",
    );
}
