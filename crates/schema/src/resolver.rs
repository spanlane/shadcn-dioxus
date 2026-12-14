use std::collections::{BTreeMap, BTreeSet, VecDeque};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::address::{ItemAddress, is_local_file, is_url, parse_namespace_and_item, resolve_item_address};
use crate::registry::{
    CargoDependency, CssTree, CssValue, RegistryItem, RegistryItemCssVars, RegistryItemFile,
    RegistryItemType,
};

/// Trait implemented by items that can participate in topological dependency resolution.
pub trait ResolvableItem {
    fn item_name(&self) -> &str;
    fn item_source(&self) -> Option<&str> {
        None
    }
    fn item_type(&self) -> RegistryItemType;
    fn registry_dependencies(&self) -> &[String];
}

impl ResolvableItem for RegistryItem {
    fn item_name(&self) -> &str {
        &self.name
    }

    fn item_type(&self) -> RegistryItemType {
        self.item_type
    }

    fn registry_dependencies(&self) -> &[String] {
        self.registry_dependencies.as_deref().unwrap_or(&[])
    }
}

/// Wrapper pairing a `RegistryItem` (or any `ResolvableItem`) with its fetch/source identifier
/// so multiple items sharing the same `name` from distinct sources remain distinguishable.
#[derive(Debug, Clone, PartialEq)]
pub struct SourcedItem<T> {
    pub item: T,
    pub source: Option<String>,
}

impl<T> SourcedItem<T> {
    pub fn new(item: T, source: Option<String>) -> Self {
        Self { item, source }
    }
}

impl<T: ResolvableItem> ResolvableItem for SourcedItem<T> {
    fn item_name(&self) -> &str {
        self.item.item_name()
    }

    fn item_source(&self) -> Option<&str> {
        self.source.as_deref().or_else(|| self.item.item_source())
    }

    fn item_type(&self) -> RegistryItemType {
        self.item.item_type()
    }

    fn registry_dependencies(&self) -> &[String] {
        self.item.registry_dependencies()
    }
}

/// Result of Kahn topological sorting, preserving any cyclic item names explicitly.
#[derive(Debug, Clone, PartialEq)]
pub struct TopologicalSortResult<T> {
    /// Items ordered with dependencies before dependents and `registry:theme` items stably first.
    /// Any items participating in a cycle are appended after acyclic items (never dropped).
    pub sorted: Vec<T>,
    /// Names of items that could not be ordered acyclically due to a dependency cycle.
    pub cyclic_items: Vec<String>,
}

/// Computes the deterministic `name::sha256(source)[0..8]` node identity matching `resolver.ts:644-656`.
pub fn compute_item_hash(name: &str, source: Option<&str>) -> String {
    let identifier = source.filter(|s| !s.is_empty()).unwrap_or(name);
    let digest = Sha256::digest(identifier.as_bytes());
    format!(
        "{name}::{:02x}{:02x}{:02x}{:02x}",
        digest[0], digest[1], digest[2], digest[3]
    )
}

/// Sorts registry items topologically using Kahn's FIFO algorithm with `name::sha256(source)[0..8]`
/// node identity, followed by a stable `registry:theme`-first sort.
pub fn resolve_topological_order<T: ResolvableItem>(items: Vec<T>) -> TopologicalSortResult<T> {
    let mut node_order: Vec<String> = Vec::with_capacity(items.len());
    let mut node_items: BTreeMap<String, T> = BTreeMap::new();
    let mut in_degree: BTreeMap<String, usize> = BTreeMap::new();
    let mut adjacency: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut dep_to_hashes: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for item in items {
        let name = item.item_name().to_string();
        let source = item
            .item_source()
            .filter(|s| !s.is_empty())
            .unwrap_or(&name)
            .to_string();
        let hash = compute_item_hash(&name, Some(&source));

        if !node_items.contains_key(&hash) {
            node_order.push(hash.clone());
            in_degree.insert(hash.clone(), 0);
            adjacency.insert(hash.clone(), Vec::new());

            dep_to_hashes
                .entry(name.clone())
                .or_default()
                .push(hash.clone());
            if source != name {
                dep_to_hashes
                    .entry(source)
                    .or_default()
                    .push(hash.clone());
            }
        }
        node_items.insert(hash, item);
    }

    for item_hash in &node_order {
        let deps: Vec<String> = node_items
            .get(item_hash)
            .map(|item| item.registry_dependencies().to_vec())
            .unwrap_or_default();

        for dep in deps {
            let dep_hash = if let Some(exact) = dep_to_hashes.get(&dep) {
                exact.first().cloned()
            } else {
                let fallback_name = extract_item_name_from_dependency(&dep);
                dep_to_hashes
                    .get(&fallback_name)
                    .and_then(|matches| matches.first().cloned())
            };

            if let Some(dep_hash) = dep_hash
                && node_items.contains_key(&dep_hash)
            {
                adjacency
                    .entry(dep_hash)
                    .or_default()
                    .push(item_hash.clone());
                if let Some(deg) = in_degree.get_mut(item_hash) {
                    *deg += 1;
                }
            }
        }
    }

    let mut queue: VecDeque<String> = VecDeque::new();
    for hash in &node_order {
        if in_degree.get(hash).copied().unwrap_or(0) == 0 {
            queue.push_back(hash.clone());
        }
    }

    let mut sorted_hashes: Vec<String> = Vec::with_capacity(node_order.len());
    while let Some(current_hash) = queue.pop_front() {
        sorted_hashes.push(current_hash.clone());

        if let Some(dependents) = adjacency.get(&current_hash) {
            for dep_hash in dependents {
                if let Some(deg) = in_degree.get_mut(dep_hash) {
                    *deg = deg.saturating_sub(1);
                    if *deg == 0 {
                        queue.push_back(dep_hash.clone());
                    }
                }
            }
        }
    }

    let mut cyclic_items = Vec::new();
    if sorted_hashes.len() != node_order.len() {
        let visited: BTreeSet<String> = sorted_hashes.iter().cloned().collect();
        for hash in &node_order {
            if !visited.contains(hash) {
                if let Some(item) = node_items.get(hash) {
                    cyclic_items.push(item.item_name().to_string());
                }
                sorted_hashes.push(hash.clone());
            }
        }
    }

    let mut sorted: Vec<T> = sorted_hashes
        .into_iter()
        .filter_map(|hash| node_items.remove(&hash))
        .collect();

    // Post-Kahn stable sort placing `registry:theme` items first.
    sorted.sort_by_key(|item| {
        if item.item_type() == RegistryItemType::RegistryTheme {
            0u8
        } else {
            1u8
        }
    });

    TopologicalSortResult {
        sorted,
        cyclic_items,
    }
}

/// Merged output produced by `merge_registry_items`.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MergedRegistryItems {
    pub dependencies: Vec<String>,
    pub dev_dependencies: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cargo_dependencies: Vec<CargoDependency>,
    pub files: Vec<RegistryItemFile>,
    pub css_vars: RegistryItemCssVars,
    pub css: CssTree,
    pub env_vars: BTreeMap<String, String>,
    pub docs: String,
    pub fonts: Vec<RegistryItem>,
}

/// Merges an ordered slice of `RegistryItem`s:
/// - Deep-merges `css_vars`, `css`, and `env_vars` (later entries win on scalar conflicts).
/// - Concatenates `dependencies`, `dev_dependencies`, and `docs` (`"{doc}\n"`).
/// - Deduplicates `cargo_dependencies` by `(name, target)`, unioning sorted unique `features`.
/// - Deduplicates `files` by resolved key (`target` if non-empty, else `path`) with last-one-wins.
/// - Collects `registry:font` items with a `font` spec into `fonts`.
pub fn merge_registry_items(items: &[RegistryItem]) -> MergedRegistryItems {
    let mut merged = MergedRegistryItems::default();
    let mut file_positions: BTreeMap<String, usize> = BTreeMap::new();
    let mut cargo_dep_positions: BTreeMap<(String, Option<String>), usize> = BTreeMap::new();

    for item in items {
        if let Some(deps) = &item.dependencies {
            merged.dependencies.extend(deps.iter().cloned());
        }
        if let Some(dev_deps) = &item.dev_dependencies {
            merged.dev_dependencies.extend(dev_deps.iter().cloned());
        }
        if let Some(cargo_deps) = &item.cargo_dependencies {
            for dep in cargo_deps {
                let key = (dep.name.clone(), dep.target.clone());
                if let Some(&idx) = cargo_dep_positions.get(&key) {
                    merge_cargo_dependency(&mut merged.cargo_dependencies[idx], dep);
                } else {
                    let idx = merged.cargo_dependencies.len();
                    cargo_dep_positions.insert(key, idx);
                    merged
                        .cargo_dependencies
                        .push(normalize_cargo_dependency(dep));
                }
            }
        }
        if let Some(css_vars) = &item.css_vars {
            merge_css_vars(&mut merged.css_vars, css_vars);
        }
        if let Some(css) = &item.css {
            merge_css_tree(&mut merged.css, css);
        }
        if let Some(env_vars) = &item.env_vars {
            for (k, v) in env_vars {
                merged.env_vars.insert(k.clone(), v.clone());
            }
        }
        if let Some(docs) = &item.docs {
            merged.docs.push_str(docs);
            merged.docs.push('\n');
        }
        if let Some(files) = &item.files {
            for file in files {
                let key = file
                    .target
                    .as_deref()
                    .filter(|t| !t.is_empty())
                    .unwrap_or(&file.path)
                    .to_string();
                if let Some(&idx) = file_positions.get(&key) {
                    merged.files[idx] = file.clone();
                } else {
                    let idx = merged.files.len();
                    file_positions.insert(key, idx);
                    merged.files.push(file.clone());
                }
            }
        }
        if item.item_type == RegistryItemType::RegistryFont && item.font.is_some() {
            merged.fonts.push(item.clone());
        }
    }

    merged
}

fn normalize_cargo_dependency(dep: &CargoDependency) -> CargoDependency {
    let features: Vec<String> = dep
        .features
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let default_features = if dep.default_features == Some(false) {
        Some(false)
    } else {
        None
    };
    CargoDependency {
        name: dep.name.clone(),
        version: dep.version.clone(),
        features,
        default_features,
        target: dep.target.clone(),
    }
}

fn merge_cargo_dependency(existing: &mut CargoDependency, incoming: &CargoDependency) {
    if (existing.version.is_empty() || existing.version == "*")
        && !incoming.version.is_empty()
        && incoming.version != "*"
    {
        existing.version = incoming.version.clone();
    } else if existing.version.is_empty() && !incoming.version.is_empty() {
        existing.version = incoming.version.clone();
    }

    let mut features: BTreeSet<String> = existing.features.iter().cloned().collect();
    features.extend(incoming.features.iter().cloned());
    existing.features = features.into_iter().collect();

    if existing.default_features != Some(false) || incoming.default_features != Some(false) {
        existing.default_features = None;
    }
}

fn merge_css_vars(target: &mut RegistryItemCssVars, incoming: &RegistryItemCssVars) {
    merge_opt_string_map(&mut target.theme, &incoming.theme);
    merge_opt_string_map(&mut target.light, &incoming.light);
    merge_opt_string_map(&mut target.dark, &incoming.dark);
}

fn merge_opt_string_map(
    target: &mut Option<BTreeMap<String, String>>,
    incoming: &Option<BTreeMap<String, String>>,
) {
    let Some(src) = incoming else {
        return;
    };
    let dst = target.get_or_insert_with(BTreeMap::new);
    for (k, v) in src {
        dst.insert(k.clone(), v.clone());
    }
}

fn merge_css_tree(target: &mut CssTree, incoming: &CssTree) {
    for (key, value) in incoming {
        match (target.get_mut(key), value) {
            (Some(CssValue::Map(dst_map)), CssValue::Map(src_map)) => {
                merge_css_tree(dst_map, src_map);
            }
            (Some(CssValue::Array(dst_arr)), CssValue::Array(src_arr)) => {
                dst_arr.extend(src_arr.iter().cloned());
            }
            _ => {
                target.insert(key.clone(), value.clone());
            }
        }
    }
}

fn extract_item_name_from_dependency(dependency: &str) -> String {
    if let Ok(ItemAddress::GitHub { item, .. }) = resolve_item_address(dependency) {
        return item;
    }

    if is_url(dependency) {
        let without_query = dependency
            .split(['?', '#'])
            .next()
            .unwrap_or(dependency);
        let segment = without_query.rsplit('/').next().unwrap_or(without_query);
        return segment.strip_suffix(".json").unwrap_or(segment).to_string();
    }

    if is_local_file(dependency) {
        let normalized = dependency.replace('\\', "/");
        let segment = normalized.rsplit('/').next().unwrap_or(&normalized);
        return segment.strip_suffix(".json").unwrap_or(segment).to_string();
    }

    let (_, item) = parse_namespace_and_item(dependency);
    item.to_string()
}
