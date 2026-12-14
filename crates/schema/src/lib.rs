#![forbid(unsafe_code)]

pub mod address;
pub mod config;
pub mod env;
pub mod error;
pub mod json_schema;
pub mod preset;
pub mod registry;
pub mod resolver;
pub mod safety;
pub mod themes;
pub mod urls;

pub use self::address::*;
pub use self::config::*;
pub use self::env::*;
pub use self::error::*;
pub use self::json_schema::*;
pub use self::preset::*;
pub use self::registry::*;
pub use self::resolver::*;
pub use self::safety::*;
pub use self::themes::{
    BASE_COLOR_NAMES, DEFAULT_DESTRUCTIVE_FOREGROUND_RGBA8, ResolvedThemeVars, STYLE_METADATA,
    SemanticPalette, SemanticToken, StyleMetadata, THEME_DEFS, ThemeDef, ThemeDefExt, all_themes,
    base_color_names, find_theme, font_css_family, google_fonts_url, oklch_to_srgb_rgba8,
    radius_css_value, resolve_preset_palette, resolve_theme_vars,
};
pub use self::urls::*;

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;

    #[test]
    fn components_json_defaults_and_validation() {
        let raw = r#"{
            "tailwind": {
                "css": "assets/tailwind.css",
                "baseColor": "neutral"
            },
            "aliases": {
                "components": "crate::components",
                "utils": "crate::lib::utils"
            },
            "registries": {
                "@acme": "https://acme.dev/r/{name}.json",
                "@private_ui": {
                    "url": "https://private.dev/r/{name}.json",
                    "params": { "version": "1" },
                    "headers": { "Authorization": "Bearer ${ACME_TOKEN}" }
                }
            }
        }"#;

        let cfg: ComponentsJson = serde_json::from_str(raw).expect("valid components.json");
        assert_eq!(cfg.style, "nova");
        assert_eq!(cfg.icon_library.as_deref(), Some("lucide"));
        assert!(!cfg.rtl);
        assert_eq!(cfg.menu_color, MenuColor::Default);
        assert_eq!(cfg.menu_accent, MenuAccent::Subtle);
        assert!(cfg.tailwind.css_variables);
        assert_eq!(cfg.aliases.src_root.as_deref(), Some("src"));
        assert!(cfg.validate().is_ok());

        // Namespace validation
        assert!(is_valid_namespace("@a"));
        assert!(is_valid_namespace("@v0"));
        assert!(is_valid_namespace("@acme-ui_1"));
        assert!(!is_valid_namespace("acme"));
        assert!(!is_valid_namespace("@"));
        assert!(!is_valid_namespace("@-bad"));
        assert!(!is_valid_namespace("@bad-"));
        assert!(!is_valid_namespace("@bad/ns"));

        // Missing {name} placeholder fails validation
        let mut bad = cfg.clone();
        bad.registries.insert(
            "@broken".to_string(),
            RegistryConfigItem::Simple("https://broken.dev/r/static.json".to_string()),
        );
        assert!(matches!(
            bad.validate(),
            Err(SchemaError::MissingNamePlaceholder { .. })
        ));
    }

    #[test]
    fn registry_item_types_and_invariants() {
        let all_types = [
            ("registry:lib", RegistryItemType::RegistryLib),
            ("registry:block", RegistryItemType::RegistryBlock),
            ("registry:component", RegistryItemType::RegistryComponent),
            ("registry:ui", RegistryItemType::RegistryUi),
            ("registry:hook", RegistryItemType::RegistryHook),
            ("registry:page", RegistryItemType::RegistryPage),
            ("registry:file", RegistryItemType::RegistryFile),
            ("registry:theme", RegistryItemType::RegistryTheme),
            ("registry:style", RegistryItemType::RegistryStyle),
            ("registry:item", RegistryItemType::RegistryItem),
            ("registry:base", RegistryItemType::RegistryBase),
            ("registry:font", RegistryItemType::RegistryFont),
            ("registry:example", RegistryItemType::RegistryExample),
            ("registry:internal", RegistryItemType::RegistryInternal),
        ];

        for (expected_str, ty) in all_types {
            let json = serde_json::to_string(&ty).expect("serialize type");
            assert_eq!(json, format!("\"{expected_str}\""));
            let parsed: RegistryItemType = serde_json::from_str(&json).expect("deserialize type");
            assert_eq!(parsed, ty);
            assert_eq!(ty.as_str(), expected_str);
        }

        // registry:file without target fails
        let file_missing_target = RegistryItemFile {
            path: "config.toml".to_string(),
            content: None,
            item_type: RegistryItemType::RegistryFile,
            target: None,
        };
        assert!(matches!(
            file_missing_target.validate(),
            Err(SchemaError::InvalidRegistryItemFile { .. })
        ));

        // registry:page with target passes
        let page_with_target = RegistryItemFile {
            path: "page.rs".to_string(),
            content: None,
            item_type: RegistryItemType::RegistryPage,
            target: Some("src/pages/home.rs".to_string()),
        };
        assert!(page_with_target.validate().is_ok());

        // registry:font without font spec fails
        let mut font_item = RegistryItem::new("font-inter", RegistryItemType::RegistryFont);
        assert!(matches!(
            font_item.validate(),
            Err(SchemaError::MissingFontSpec { .. })
        ));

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
        assert!(font_item.validate().is_ok());
    }

    #[test]
    fn safety_is_safe_target_failure_modes() {
        let root = "/workspace/project";

        // Safe paths
        assert!(is_safe_target("", root));
        assert!(is_safe_target(".", root));
        assert!(is_safe_target("src/components/ui/button.rs", root));
        assert!(is_safe_target("pages/[[...slug]].tsx", root));
        assert!(is_safe_target("app/[...catchall]/page.tsx", root));
        assert!(is_safe_target("~/foo.json", root));
        assert!(is_safe_target("/workspace/project/src/lib.rs", root));
        assert!(is_safe_target("/workspace/app", "/workspace/app"));
        assert!(is_safe_target(".", "/workspace/app"));

        // Unsafe paths: traversal, double-encoding, null bytes, malformed %, control chars, drive letters
        assert!(!is_safe_target("../etc/passwd", root));
        assert!(!is_safe_target("src/../../etc/passwd", root));
        assert!(!is_safe_target("%2e%2e%2fetc/passwd", root));
        assert!(!is_safe_target("%252e%252e%252fetc/passwd", root));
        assert!(!is_safe_target("foo/%zz/bar", root));
        assert!(!is_safe_target("foo\0bar.rs", root));
        assert!(!is_safe_target("foo%00bar.rs", root));
        assert!(!is_safe_target("foo\x07bar.rs", root));
        assert!(!is_safe_target("~/../secret.json", root));
        assert!(!is_safe_target("/etc/passwd", root));
        assert!(!is_safe_target("/workspace/project-evil/file.rs", root));
        assert!(!is_safe_target("C:\\Windows\\System32\\cmd.exe", root));
        assert!(!is_safe_target("D:/evil/file.rs", "C:/project"));
    }

    #[test]
    fn address_five_tier_precedence_and_strict_github_ref() {
        assert_eq!(
            resolve_item_address("https://example.com/r/button.json").unwrap(),
            ItemAddress::Url {
                url: "https://example.com/r/button.json".to_string(),
            }
        );

        assert_eq!(
            resolve_item_address("./local/button.json").unwrap(),
            ItemAddress::File {
                path: "./local/button.json".to_string(),
            }
        );

        assert_eq!(
            resolve_item_address("@acme/button").unwrap(),
            ItemAddress::Namespace {
                namespace: "@acme".to_string(),
                item: "button".to_string(),
            }
        );

        assert_eq!(
            resolve_item_address("shadcn-ui/ui/button#main").unwrap(),
            ItemAddress::GitHub {
                owner: "shadcn-ui".to_string(),
                repo: "ui".to_string(),
                item: "button".to_string(),
                git_ref: Some("main".to_string()),
            }
        );

        assert_eq!(
            resolve_item_address("button").unwrap(),
            ItemAddress::Shadcn {
                item: "button".to_string(),
            }
        );

        // Invalid GitHub #ref MUST error and NEVER fall through to Shadcn
        assert!(matches!(
            resolve_item_address("shadcn-ui/ui/button#-bad"),
            Err(SchemaError::InvalidGitHubRef { .. })
        ));
        assert!(matches!(
            resolve_item_address("shadcn-ui/ui/button#bad ref"),
            Err(SchemaError::InvalidGitHubRef { .. })
        ));
        assert!(matches!(
            resolve_item_address("shadcn-ui/ui/button#bad\x01ref"),
            Err(SchemaError::InvalidGitHubRef { .. })
        ));
        assert!(matches!(
            resolve_item_address("shadcn-ui/ui/button#"),
            Err(SchemaError::InvalidGitHubRef { .. })
        ));
    }

    #[test]
    fn env_extraction_validation_and_header_omission() {
        let extracted = extract_env_vars("https://${HOST}/r/${NAME}/${HOST}");
        assert_eq!(extracted, vec!["HOST", "NAME", "HOST"]);

        let mut params = BTreeMap::new();
        params.insert("token".to_string(), "${PARAM_TOKEN}".to_string());
        params.insert("empty".to_string(), "${MISSING_PARAM}".to_string());

        let mut headers = BTreeMap::new();
        headers.insert("Authorization".to_string(), "Bearer ${API_TOKEN}".to_string());
        headers.insert("X-Optional".to_string(), "Bearer ${MISSING}".to_string());
        headers.insert("X-Static".to_string(), "static-val".to_string());

        let cfg = RegistryConfigItem::Advanced {
            url: "https://${REGISTRY_HOST}/styles/{style}/{name}.json".to_string(),
            params: Some(params),
            headers: Some(headers),
        };

        let all_vars = extract_env_vars_from_registry_config(&cfg);
        assert_eq!(
            all_vars,
            BTreeSet::from([
                "API_TOKEN".to_string(),
                "MISSING".to_string(),
                "MISSING_PARAM".to_string(),
                "PARAM_TOKEN".to_string(),
                "REGISTRY_HOST".to_string(),
            ])
        );

        // Fail-closed validation when vars are missing
        let lookup = |k: &str| match k {
            "REGISTRY_HOST" => Some("registry.example.com".to_string()),
            "API_TOKEN" => Some("secret-123".to_string()),
            "PARAM_TOKEN" => Some("p-456".to_string()),
            _ => None,
        };
        let err = validate_registry_config("@acme", &cfg, lookup).unwrap_err();
        assert_eq!(
            err,
            SchemaError::MissingEnvVars {
                registry: "@acme".to_string(),
                missing: vec!["MISSING".to_string(), "MISSING_PARAM".to_string()],
            }
        );

        // Header inclusion/omission
        assert!(!should_include_header("Bearer ${MISSING}", "Bearer "));
        assert!(should_include_header("Bearer ${API_TOKEN}", "Bearer secret-123"));
        assert!(should_include_header("static-val", "static-val"));
        assert!(!should_include_header("   ", "   "));

        let built_headers = build_registry_headers(&cfg, lookup);
        assert_eq!(
            built_headers.get("Authorization").map(String::as_str),
            Some("Bearer secret-123")
        );
        assert!(!built_headers.contains_key("X-Optional"));
        assert_eq!(
            built_headers.get("X-Static").map(String::as_str),
            Some("static-val")
        );

        let url = build_registry_url("button", &cfg, Some("nova"), lookup);
        assert_eq!(
            url,
            "https://registry.example.com/styles/nova/button.json?token=p-456"
        );
    }

    #[test]
    fn preset_v1_and_v2_vectors_and_out_of_range_fallback() {
        // Exact V2 vectors round-trip bit-identically
        for code in ["b0", "b4rvdY0k5R", "b4xFeBLg4O", "b4DyUxJfIn"] {
            assert!(is_preset_code(code), "expected valid preset code: {code}");
            let decoded = decode_preset(code).expect("decode V2 preset");
            assert_eq!(encode_preset(&decoded), code, "bit-identical V2 round-trip for {code}");
        }

        // Default V2 vector checks
        let b0 = decode_preset("b0").unwrap();
        assert_eq!(b0, PresetConfig::default());
        assert_eq!(b0.style, "nova");
        assert_eq!(b0.chart_color.as_deref(), Some("neutral"));
        assert_eq!(b0.font_heading, "inherit");

        // Exact V1 vectors
        for code in ["a0", "aurkBCL"] {
            assert!(is_preset_code(code), "expected valid V1 preset code: {code}");
            let decoded = decode_preset(code).expect("decode V1 preset");
            assert_eq!(decoded.chart_color, None);
            assert_eq!(decoded.font_heading, "inherit");
        }
        let a0 = decode_preset("a0").unwrap();
        assert_eq!(a0.style, "nova");
        assert_eq!(a0.theme, "neutral");
        assert_eq!(encode_preset(&a0), "b0");

        // V1 chart color compat map
        assert_eq!(v1_chart_color_for_base("neutral"), Some("blue"));
        assert_eq!(v1_chart_color_for_base("taupe"), Some("cyan"));
        assert_eq!(v1_chart_color_for_base("blue"), None);

        // Out-of-range bit index (menuColor = 7 > 3) falls back to index 0 ("default")
        let fallback = decode_preset("b7").unwrap();
        assert_eq!(fallback.menu_color, "default");

        // Invalid codes rejected
        assert!(!is_preset_code(""));
        assert!(!is_preset_code("b"));
        assert!(!is_preset_code("c0"));
        assert!(decode_preset("c123").is_none());
        assert!(decode_preset("b!@#").is_none());
    }

    #[test]
    fn resolver_kahn_order_theme_first_cycles_and_deep_merge() {
        let mut button = RegistryItem::new("button", RegistryItemType::RegistryUi);
        button.registry_dependencies = Some(vec!["utils".to_string()]);
        button.dependencies = Some(vec!["monoxus".to_string()]);
        button.docs = Some("Button docs".to_string());
        button.files = Some(vec![RegistryItemFile {
            path: "ui/button.rs".to_string(),
            content: Some("v1".to_string()),
            item_type: RegistryItemType::RegistryUi,
            target: None,
        }]);

        let mut utils = RegistryItem::new("utils", RegistryItemType::RegistryLib);
        utils.dependencies = Some(vec!["tw_merge".to_string()]);
        utils.css_vars = Some(RegistryItemCssVars {
            theme: None,
            light: Some(BTreeMap::from([
                ("--radius".to_string(), "0.5rem".to_string()),
                ("--bg".to_string(), "white".to_string()),
            ])),
            dark: None,
        });

        let mut theme = RegistryItem::new("theme-neutral", RegistryItemType::RegistryTheme);
        theme.css_vars = Some(RegistryItemCssVars {
            theme: None,
            light: Some(BTreeMap::from([(
                "--radius".to_string(),
                "0.625rem".to_string(),
            )])),
            dark: Some(BTreeMap::from([("--bg".to_string(), "black".to_string())])),
        });
        theme.files = Some(vec![RegistryItemFile {
            path: "ui/button.rs".to_string(),
            content: Some("v2-override".to_string()),
            item_type: RegistryItemType::RegistryUi,
            target: None,
        }]);

        let result = resolve_topological_order(vec![button.clone(), utils.clone(), theme.clone()]);
        assert!(result.cyclic_items.is_empty());
        let names: Vec<&str> = result.sorted.iter().map(|i| i.name.as_str()).collect();
        // registry:theme is stably sorted first; utils precedes button
        assert_eq!(names, vec!["theme-neutral", "utils", "button"]);

        // Deep merge & last-one-wins files
        let merged = merge_registry_items(&[utils, theme, button]);
        assert_eq!(merged.dependencies, vec!["tw_merge", "monoxus"]);
        assert_eq!(merged.docs, "Button docs\n");
        let light = merged.css_vars.light.as_ref().unwrap();
        assert_eq!(light.get("--radius").map(String::as_str), Some("0.625rem"));
        assert_eq!(light.get("--bg").map(String::as_str), Some("white"));
        assert_eq!(merged.files.len(), 1);
        assert_eq!(merged.files[0].content.as_deref(), Some("v1"));

        // Duplicate item names from distinct sources remain distinct nodes
        let dup_a = SourcedItem::new(
            RegistryItem::new("card", RegistryItemType::RegistryUi),
            Some("https://a.dev/r/card.json".to_string()),
        );
        let dup_b = SourcedItem::new(
            RegistryItem::new("card", RegistryItemType::RegistryUi),
            Some("https://b.dev/r/card.json".to_string()),
        );
        let dup_res = resolve_topological_order(vec![dup_a, dup_b]);
        assert_eq!(dup_res.sorted.len(), 2);

        // Cycle detection does not panic and reports cyclic_items explicitly
        let mut cyc_a = RegistryItem::new("a", RegistryItemType::RegistryUi);
        cyc_a.registry_dependencies = Some(vec!["b".to_string()]);
        let mut cyc_b = RegistryItem::new("b", RegistryItemType::RegistryUi);
        cyc_b.registry_dependencies = Some(vec!["a".to_string()]);
        let cyc_res = resolve_topological_order(vec![cyc_a, cyc_b]);
        assert_eq!(cyc_res.sorted.len(), 2);
        assert_eq!(cyc_res.cyclic_items, vec!["a", "b"]);
    }

    #[test]
    fn json_schema_generation_succeeds() {
        let components = components_json_schema();
        assert_eq!(components["title"], "ComponentsJson");
        assert!(components["properties"]["tailwind"].is_object());

        let registry = registry_json_schema();
        assert_eq!(registry["title"], "Registry");
        assert!(registry["properties"]["items"].is_object());

        let item = registry_item_json_schema();
        assert_eq!(item["title"], "RegistryItem");
        assert!(item["properties"]["type"].is_object());
        assert!(item["properties"]["cargoDependencies"].is_object());
    }

    #[test]
    fn cargo_dependency_serde_roundtrip_and_legacy_compat() {
        // Without cargoDependencies: omitted from serialized JSON
        let plain = RegistryItem::new("button", RegistryItemType::RegistryUi);
        let plain_val = serde_json::to_value(&plain).expect("serialize plain item");
        assert!(plain_val.get("cargoDependencies").is_none());

        // Legacy JSON omitting cargoDependencies deserializes cleanly
        let legacy_json = r#"{
            "name": "button",
            "type": "registry:ui",
            "dependencies": ["monoxus@0.4.2"]
        }"#;
        let legacy_item: RegistryItem =
            serde_json::from_str(legacy_json).expect("deserialize legacy item");
        assert_eq!(legacy_item.dependencies, Some(vec!["monoxus@0.4.2".to_string()]));
        assert_eq!(legacy_item.cargo_dependencies, None);

        // With cargoDependencies: camelCase serialization and full round-trip
        let mut with_cargo = RegistryItem::new("sidebar", RegistryItemType::RegistryUi);
        with_cargo.cargo_dependencies = Some(vec![
            CargoDependency {
                name: "web-sys".to_string(),
                version: "0.3.107".to_string(),
                features: vec!["Document".to_string(), "Window".to_string()],
                default_features: None,
                target: Some("cfg(target_arch = \"wasm32\")".to_string()),
            },
            CargoDependency {
                name: "serde".to_string(),
                version: "1".to_string(),
                features: vec![],
                default_features: Some(false),
                target: None,
            },
        ]);

        let serialized = serde_json::to_value(&with_cargo).expect("serialize with cargoDeps");
        let arr = serialized["cargoDependencies"]
            .as_array()
            .expect("cargoDependencies array");
        assert_eq!(arr.len(), 2);
        assert_eq!(arr[0]["name"], "web-sys");
        assert_eq!(arr[0]["target"], "cfg(target_arch = \"wasm32\")");
        assert!(arr[0].get("defaultFeatures").is_none());
        assert_eq!(arr[1]["defaultFeatures"], false);
        assert!(arr[1].get("features").is_none());
        assert!(arr[1].get("target").is_none());

        let roundtripped: RegistryItem =
            serde_json::from_value(serialized).expect("round-trip RegistryItem");
        assert_eq!(roundtripped, with_cargo);
    }

    #[test]
    fn merge_registry_items_deduplicates_cargo_dependencies_by_name_and_target() {
        let mut use_mobile = RegistryItem::new("use-mobile", RegistryItemType::RegistryHook);
        use_mobile.cargo_dependencies = Some(vec![
            CargoDependency {
                name: "web-sys".to_string(),
                version: "0.3.107".to_string(),
                features: vec![
                    "Window".to_string(),
                    "MediaQueryList".to_string(),
                    "Window".to_string(),
                ],
                default_features: Some(false),
                target: Some("cfg(target_arch = \"wasm32\")".to_string()),
            },
            CargoDependency {
                name: "foo".to_string(),
                version: "*".to_string(),
                features: vec!["b".to_string()],
                default_features: Some(false),
                target: None,
            },
        ]);

        let mut sidebar = RegistryItem::new("sidebar", RegistryItemType::RegistryUi);
        sidebar.cargo_dependencies = Some(vec![
            CargoDependency {
                name: "web-sys".to_string(),
                version: "0.3.107".to_string(),
                features: vec![
                    "HtmlDocument".to_string(),
                    "Window".to_string(),
                    "Document".to_string(),
                ],
                default_features: Some(false),
                target: Some("cfg(target_arch = \"wasm32\")".to_string()),
            },
            // Same crate name under a different target stays distinct
            CargoDependency {
                name: "web-sys".to_string(),
                version: "0.3.107".to_string(),
                features: vec!["Element".to_string()],
                default_features: None,
                target: None,
            },
            // Same (name, target) where one needs default features -> default_features becomes None,
            // and explicit version replaces wildcard "*"
            CargoDependency {
                name: "foo".to_string(),
                version: "1.2".to_string(),
                features: vec!["a".to_string()],
                default_features: None,
                target: None,
            },
        ]);

        let merged = merge_registry_items(&[use_mobile, sidebar]);
        assert_eq!(merged.cargo_dependencies.len(), 3);

        assert_eq!(
            merged.cargo_dependencies[0],
            CargoDependency {
                name: "web-sys".to_string(),
                version: "0.3.107".to_string(),
                features: vec![
                    "Document".to_string(),
                    "HtmlDocument".to_string(),
                    "MediaQueryList".to_string(),
                    "Window".to_string(),
                ],
                default_features: Some(false),
                target: Some("cfg(target_arch = \"wasm32\")".to_string()),
            }
        );

        assert_eq!(
            merged.cargo_dependencies[1],
            CargoDependency {
                name: "foo".to_string(),
                version: "1.2".to_string(),
                features: vec!["a".to_string(), "b".to_string()],
                default_features: None,
                target: None,
            }
        );

        assert_eq!(
            merged.cargo_dependencies[2],
            CargoDependency {
                name: "web-sys".to_string(),
                version: "0.3.107".to_string(),
                features: vec!["Element".to_string()],
                default_features: None,
                target: None,
            }
        );
    }

    #[test]
    fn tailwind_config_default_css_avoids_output_collision() {
        let cfg = TailwindConfig::default();
        assert_eq!(cfg.css, "assets/input.css");
        assert_eq!(ComponentsJson::default().tailwind.css, "assets/input.css");
    }

    #[test]
    fn default_site_origin_derives_all_url_constants() {
        assert_eq!(
            DEFAULT_SITE_ORIGIN,
            "https://shadcn-dioxus-site.gocoder7.workers.dev"
        );
        assert_eq!(
            DEFAULT_REGISTRY_URL,
            format!("{DEFAULT_SITE_ORIGIN}/r")
        );
        assert_eq!(
            REGISTRY_SCHEMA_URL,
            format!("{DEFAULT_SITE_ORIGIN}/schema/registry.json")
        );
        assert_eq!(
            REGISTRY_ITEM_SCHEMA_URL,
            format!("{DEFAULT_SITE_ORIGIN}/schema/registry-item.json")
        );
        assert_eq!(
            COMPONENTS_SCHEMA_URL,
            format!("{DEFAULT_SITE_ORIGIN}/schema/components.json")
        );
        assert_eq!(
            DEFAULT_REGISTRY_STYLE_TEMPLATE,
            format!("{DEFAULT_SITE_ORIGIN}/r/styles/{{style}}/{{name}}.json")
        );

        // ThemeDef::to_registry_item uses the SSoT REGISTRY_ITEM_SCHEMA_URL
        let neutral = find_theme("neutral").expect("neutral theme");
        assert_eq!(
            neutral.to_registry_item().schema.as_deref(),
            Some(REGISTRY_ITEM_SCHEMA_URL)
        );
    }
}
