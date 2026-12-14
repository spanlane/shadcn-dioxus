use std::collections::{BTreeMap, HashSet, VecDeque};

use anyhow::Result;
use shadcn_dioxus_schema::{
    CargoDependency, CssTree, RegistryItem, RegistryItemCssVars, RegistryItemFile, SourcedItem,
    merge_registry_items, resolve_topological_order,
};

use crate::fetcher::RegistryClient;

/// Fully resolved, topologically ordered, and merged registry dependency tree.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedTree {
    pub items: Vec<RegistryItem>,
    pub dependencies: Vec<String>,
    pub dev_dependencies: Vec<String>,
    pub cargo_dependencies: Vec<CargoDependency>,
    pub css_vars: RegistryItemCssVars,
    pub css: CssTree,
    pub env_vars: BTreeMap<String, String>,
    pub files: Vec<RegistryItemFile>,
    pub docs: String,
    pub fonts: Vec<RegistryItem>,
    pub cyclic_items: Vec<String>,
}

/// Performs BFS transitive resolution of `registryDependencies` with a visited-set cycle guard,
/// topologically orders all fetched items via `shadcn_dioxus_schema::resolve_topological_order`,
/// and deep-merges payloads via `shadcn_dioxus_schema::merge_registry_items`.
pub fn resolve_registry_tree(
    client: &mut RegistryClient,
    items: &[String],
) -> Result<ResolvedTree> {
    let mut queue: VecDeque<String> = items.iter().cloned().collect();
    let mut visited_specs: HashSet<String> = HashSet::new();
    let mut visited_sources: HashSet<String> = HashSet::new();
    let mut sourced_items: Vec<SourcedItem<RegistryItem>> = Vec::new();

    while let Some(spec) = queue.pop_front() {
        let trimmed = spec.trim();
        if trimmed.is_empty() || !visited_specs.insert(trimmed.to_string()) {
            continue;
        }

        let (item, source) = client.fetch_item(trimmed)?;
        if !visited_sources.insert(source.clone()) {
            continue;
        }

        if let Some(reg_deps) = &item.registry_dependencies {
            for dep in reg_deps {
                let dep_trimmed = dep.trim();
                if !dep_trimmed.is_empty() && !visited_specs.contains(dep_trimmed) {
                    queue.push_back(dep_trimmed.to_string());
                }
            }
        }

        sourced_items.push(SourcedItem::new(item, Some(source)));
    }

    let topo = resolve_topological_order(sourced_items);
    let ordered_items: Vec<RegistryItem> = topo.sorted.into_iter().map(|s| s.item).collect();
    let merged = merge_registry_items(&ordered_items);

    Ok(ResolvedTree {
        items: ordered_items,
        dependencies: dedup_preserve_order(merged.dependencies),
        dev_dependencies: dedup_preserve_order(merged.dev_dependencies),
        cargo_dependencies: merged.cargo_dependencies,
        css_vars: merged.css_vars,
        css: merged.css,
        env_vars: merged.env_vars,
        files: merged.files,
        docs: merged.docs,
        fonts: merged.fonts,
        cyclic_items: topo.cyclic_items,
    })
}

fn dedup_preserve_order(items: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if seen.insert(item.clone()) {
            out.push(item);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use shadcn_dioxus_schema::{ComponentsJson, RegistryItemType};
    use tempfile::TempDir;

    fn write_item(dir: &std::path::Path, item: &RegistryItem) {
        let path = dir.join(format!("{}.json", item.name));
        fs::write(path, serde_json::to_string_pretty(item).unwrap()).unwrap();
    }

    #[test]
    fn resolves_transitive_dependencies_in_topological_order_and_guards_cycles() {
        let dir = TempDir::new().unwrap();

        let mut utils = RegistryItem::new("utils", RegistryItemType::RegistryLib);
        utils.dependencies = Some(vec!["tw_merge@0.1".to_string()]);
        write_item(dir.path(), &utils);

        let mut separator = RegistryItem::new("separator", RegistryItemType::RegistryUi);
        separator.registry_dependencies = Some(vec!["utils".to_string()]);
        separator.dependencies = Some(vec!["monoxus@0.4.2".to_string()]);
        write_item(dir.path(), &separator);

        let mut button_group = RegistryItem::new("button-group", RegistryItemType::RegistryUi);
        button_group.registry_dependencies = Some(vec!["separator".to_string(), "utils".to_string()]);
        button_group.dependencies = Some(vec!["monoxus@0.4.2".to_string()]);
        button_group.cargo_dependencies = Some(vec![CargoDependency {
            name: "web-sys".to_string(),
            version: "0.3".to_string(),
            features: vec!["Window".to_string()],
            default_features: None,
            target: Some(r#"cfg(target_arch = "wasm32")"#.to_string()),
        }]);
        write_item(dir.path(), &button_group);

        let mut theme = RegistryItem::new("theme-neutral", RegistryItemType::RegistryTheme);
        theme.css_vars = Some(RegistryItemCssVars {
            light: Some(BTreeMap::from([("--radius".to_string(), "0.5rem".to_string())])),
            ..Default::default()
        });
        write_item(dir.path(), &theme);

        let mut client = RegistryClient::new(
            dir.path(),
            ComponentsJson::default(),
            Some(dir.path().to_string_lossy().into_owned()),
            None,
        );

        let tree = resolve_registry_tree(
            &mut client,
            &["button-group".to_string(), "theme-neutral".to_string()],
        )
        .unwrap();

        assert!(tree.cyclic_items.is_empty());
        let names: Vec<&str> = tree.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, vec!["theme-neutral", "utils", "separator", "button-group"]);
        assert_eq!(tree.dependencies, vec!["tw_merge@0.1", "monoxus@0.4.2"]);
        assert_eq!(tree.cargo_dependencies.len(), 1);
        assert_eq!(tree.cargo_dependencies[0].name, "web-sys");
        assert_eq!(tree.cargo_dependencies[0].features, vec!["Window"]);
        assert_eq!(
            tree.cargo_dependencies[0].target.as_deref(),
            Some(r#"cfg(target_arch = "wasm32")"#)
        );

        // Cycle guard test
        let mut cyc_a = RegistryItem::new("cyc-a", RegistryItemType::RegistryUi);
        cyc_a.registry_dependencies = Some(vec!["cyc-b".to_string()]);
        let mut cyc_b = RegistryItem::new("cyc-b", RegistryItemType::RegistryUi);
        cyc_b.registry_dependencies = Some(vec!["cyc-a".to_string()]);
        write_item(dir.path(), &cyc_a);
        write_item(dir.path(), &cyc_b);

        let cyc_tree = resolve_registry_tree(&mut client, &["cyc-a".to_string()]).unwrap();
        assert_eq!(cyc_tree.items.len(), 2);
        assert_eq!(cyc_tree.cyclic_items, vec!["cyc-a", "cyc-b"]);
    }
}
