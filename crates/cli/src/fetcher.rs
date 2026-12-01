use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use shadcn_dioxus_schema::{
    ComponentsJson, ItemAddress, Registry, RegistryConfigItem, RegistryItem, build_registry_headers,
    build_registry_url, is_valid_namespace, resolve_item_address, validate_registry_config,
};
use sha2::{Digest, Sha256};

use crate::DEFAULT_REGISTRY_URL;

/// Registry client supporting HTTP/HTTPS (`ureq`), `file://` URIs, local directories,
/// and direct `.json` file paths, backed by an in-memory SHA-256 request cache.
#[derive(Debug)]
pub struct RegistryClient {
    cwd: PathBuf,
    config: ComponentsJson,
    registry_override: Option<String>,
    proxy: Option<String>,
    cache: HashMap<String, String>,
    cache_hits: usize,
}

impl RegistryClient {
    /// Creates a new `RegistryClient`.
    pub fn new(
        cwd: impl Into<PathBuf>,
        config: ComponentsJson,
        registry_override: Option<String>,
        proxy: Option<String>,
    ) -> Self {
        Self {
            cwd: cwd.into(),
            config,
            registry_override,
            proxy,
            cache: HashMap::new(),
            cache_hits: 0,
        }
    }

    /// Returns a reference to the active `ComponentsJson`.
    pub fn config(&self) -> &ComponentsJson {
        &self.config
    }

    /// Returns the number of cached payloads stored in memory.
    pub fn cache_len(&self) -> usize {
        self.cache.len()
    }

    /// Returns the number of in-memory cache hits served by this client.
    pub fn cache_hits(&self) -> usize {
        self.cache_hits
    }

    /// Fetches and validates a single `RegistryItem`, returning `(item, canonical_source)`.
    pub fn fetch_item(&mut self, specifier: &str) -> Result<(RegistryItem, String)> {
        let address = resolve_item_address(specifier)
            .with_context(|| format!("failed to resolve item address `{specifier}`"))?;

        let (raw_json, source) = match address {
            ItemAddress::Url { url } => {
                let raw = self.fetch_url_or_file(&url, &BTreeMap::new())?;
                (raw, url)
            }
            ItemAddress::File { path } => {
                let resolved = self.resolve_local_path(&path);
                let raw = self.read_local_file_cached(&resolved)?;
                (raw, resolved.to_string_lossy().into_owned())
            }
            ItemAddress::Namespace { namespace, item } => {
                if namespace == "@shadcn" && !self.config.registries.contains_key("@shadcn") {
                    self.fetch_from_default_registry(&item)?
                } else {
                    let reg_cfg = self
                        .config
                        .registries
                        .get(&namespace)
                        .cloned()
                        .ok_or_else(|| {
                            anyhow!(
                                "unknown registry namespace `{namespace}` (not configured in components.json)"
                            )
                        })?;
                    self.fetch_from_registry_config(&namespace, &reg_cfg, &item)?
                }
            }
            ItemAddress::GitHub {
                owner,
                repo,
                item,
                git_ref,
            } => {
                let branch = git_ref.as_deref().unwrap_or("main");
                let url = format!(
                    "https://raw.githubusercontent.com/{owner}/{repo}/{branch}/public/r/{item}.json"
                );
                let raw = self.fetch_url_or_file(&url, &BTreeMap::new())?;
                (raw, url)
            }
            ItemAddress::Shadcn { item } => self.fetch_from_default_registry(&item)?,
        };

        let item: RegistryItem = serde_json::from_str(&raw_json)
            .with_context(|| format!("failed to parse registry item JSON from `{source}`"))?;
        item.validate()
            .with_context(|| format!("invalid registry item `{}` from `{source}`", item.name))?;
        Ok((item, source))
    }

    /// Fetches the catalog (`Vec<RegistryItem>`) from the specified registry (or default).
    pub fn fetch_catalog(&mut self, registry_spec: Option<&str>) -> Result<Vec<RegistryItem>> {
        let (raw_json, source) = match registry_spec {
            Some(spec) if is_valid_namespace(spec) => {
                if spec == "@shadcn" && !self.config.registries.contains_key("@shadcn") {
                    self.fetch_catalog_from_base(&self.effective_default_registry(), &BTreeMap::new())?
                } else {
                    let reg_cfg = self
                        .config
                        .registries
                        .get(spec)
                        .cloned()
                        .ok_or_else(|| {
                            anyhow!(
                                "unknown registry namespace `{spec}` (not configured in components.json)"
                            )
                        })?;
                    let env_lookup = |k: &str| std::env::var(k).ok();
                    validate_registry_config(spec, &reg_cfg, env_lookup)
                        .with_context(|| format!("missing env vars for registry `{spec}`"))?;
                    let headers = build_registry_headers(&reg_cfg, env_lookup);
                    let url = build_registry_url(
                        "registry",
                        &reg_cfg,
                        Some(&self.config.style),
                        env_lookup,
                    );
                    if let Ok(raw) = self.fetch_url_or_file(&url, &headers) {
                        (raw, url)
                    } else {
                        let idx_url = build_registry_url(
                            "index",
                            &reg_cfg,
                            Some(&self.config.style),
                            env_lookup,
                        );
                        let raw = self.fetch_url_or_file(&idx_url, &headers)?;
                        (raw, idx_url)
                    }
                }
            }
            Some(spec) => self.fetch_catalog_from_base(spec, &BTreeMap::new())?,
            None => {
                let base = self.effective_default_registry();
                self.fetch_catalog_from_base(&base, &BTreeMap::new())?
            }
        };

        parse_catalog_json(&raw_json)
            .with_context(|| format!("failed to parse registry catalog from `{source}`"))
    }

    fn effective_default_registry(&self) -> String {
        self.registry_override
            .clone()
            .or_else(|| {
                std::env::var("SHADCN_REGISTRY_URL")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
            })
            .unwrap_or_else(|| DEFAULT_REGISTRY_URL.to_string())
    }

    fn fetch_from_registry_config(
        &mut self,
        namespace: &str,
        reg_cfg: &RegistryConfigItem,
        item: &str,
    ) -> Result<(String, String)> {
        let env_lookup = |k: &str| std::env::var(k).ok();
        validate_registry_config(namespace, reg_cfg, env_lookup)
            .with_context(|| format!("missing environment variables for registry `{namespace}`"))?;
        let headers = build_registry_headers(reg_cfg, env_lookup);
        let url = build_registry_url(item, reg_cfg, Some(&self.config.style), env_lookup);
        let raw = self.fetch_url_or_file(&url, &headers)?;
        Ok((raw, url))
    }

    fn fetch_from_default_registry(&mut self, item: &str) -> Result<(String, String)> {
        let base = self.effective_default_registry();
        if base.contains("{name}") {
            let reg_cfg = RegistryConfigItem::Simple(base);
            let env_lookup = |k: &str| std::env::var(k).ok();
            let url = build_registry_url(item, &reg_cfg, Some(&self.config.style), env_lookup);
            let raw = self.fetch_url_or_file(&url, &BTreeMap::new())?;
            return Ok((raw, url));
        }

        if is_http_url(&base) {
            let trimmed = base.trim_end_matches('/');
            let style_url = format!("{trimmed}/styles/{}/{item}.json", self.config.style);
            if let Ok(raw) = self.fetch_url_or_file(&style_url, &BTreeMap::new()) {
                return Ok((raw, style_url));
            }
            let flat_url = format!("{trimmed}/{item}.json");
            let raw = self.fetch_url_or_file(&flat_url, &BTreeMap::new())?;
            return Ok((raw, flat_url));
        }

        let dir = self.resolve_local_base(&base)?;
        let styled_path = dir
            .join("styles")
            .join(&self.config.style)
            .join(format!("{item}.json"));
        if styled_path.is_file() {
            let raw = self.read_local_file_cached(&styled_path)?;
            return Ok((raw, styled_path.to_string_lossy().into_owned()));
        }

        let flat_path = dir.join(format!("{item}.json"));
        if flat_path.is_file() {
            let raw = self.read_local_file_cached(&flat_path)?;
            return Ok((raw, flat_path.to_string_lossy().into_owned()));
        }

        bail!(
            "registry item `{item}` not found in local registry `{}` (checked `{}` and `{}`)",
            dir.display(),
            styled_path.display(),
            flat_path.display()
        )
    }

    fn fetch_catalog_from_base(
        &mut self,
        base: &str,
        headers: &BTreeMap<String, String>,
    ) -> Result<(String, String)> {
        if base.ends_with(".json") {
            let raw = self.fetch_url_or_file(base, headers)?;
            return Ok((raw, base.to_string()));
        }

        if is_http_url(base) {
            let trimmed = base.trim_end_matches('/');
            let candidates = [
                format!("{trimmed}/styles/{}/registry.json", self.config.style),
                format!("{trimmed}/registry.json"),
                format!("{trimmed}/index.json"),
            ];
            let mut last_err = None;
            for url in candidates {
                match self.fetch_url_or_file(&url, headers) {
                    Ok(raw) => return Ok((raw, url)),
                    Err(e) => last_err = Some(e),
                }
            }
            return Err(last_err.unwrap_or_else(|| anyhow!("failed to fetch catalog from `{base}`")));
        }

        let dir = self.resolve_local_base(base)?;
        let candidates = [
            dir.join("styles")
                .join(&self.config.style)
                .join("registry.json"),
            dir.join("registry.json"),
            dir.join("index.json"),
        ];
        for path in &candidates {
            if path.is_file() {
                let raw = self.read_local_file_cached(path)?;
                return Ok((raw, path.to_string_lossy().into_owned()));
            }
        }

        bail!(
            "registry catalog not found in local directory `{}` (checked styles/{}/registry.json, registry.json, index.json)",
            dir.display(),
            self.config.style
        )
    }

    fn fetch_url_or_file(
        &mut self,
        target: &str,
        headers: &BTreeMap<String, String>,
    ) -> Result<String> {
        if target.starts_with("file://") {
            let path = decode_file_uri(target)?;
            return self.read_local_file_cached(&path);
        }

        if !is_http_url(target) {
            let path = self.resolve_local_path(target);
            return self.read_local_file_cached(&path);
        }

        let key = sha256_cache_key(target, headers);
        if let Some(cached) = self.cache.get(&key) {
            self.cache_hits += 1;
            return Ok(cached.clone());
        }

        let agent = self.build_http_agent()?;
        let mut req = agent.get(target);
        for (k, v) in headers {
            req = req.set(k, v);
        }

        let resp = req
            .call()
            .with_context(|| format!("HTTP GET failed for `{target}`"))?;
        let body = resp
            .into_string()
            .with_context(|| format!("failed to read HTTP response body from `{target}`"))?;

        self.cache.insert(key, body.clone());
        Ok(body)
    }

    fn read_local_file_cached(&mut self, path: &Path) -> Result<String> {
        let key_str = format!("file:{}", path.to_string_lossy());
        let key = sha256_cache_key(&key_str, &BTreeMap::new());
        if let Some(cached) = self.cache.get(&key) {
            self.cache_hits += 1;
            return Ok(cached.clone());
        }

        let body = fs::read_to_string(path)
            .with_context(|| format!("failed to read local registry file `{}`", path.display()))?;
        self.cache.insert(key, body.clone());
        Ok(body)
    }

    fn build_http_agent(&self) -> Result<ureq::Agent> {
        let mut builder = ureq::AgentBuilder::new();
        if let Some(proxy_url) = self.proxy.as_deref().filter(|s| !s.trim().is_empty()) {
            let proxy = ureq::Proxy::new(proxy_url)
                .with_context(|| format!("invalid proxy URL `{proxy_url}`"))?;
            builder = builder.proxy(proxy);
        }
        Ok(builder.build())
    }

    fn resolve_local_base(&self, base: &str) -> Result<PathBuf> {
        if base.starts_with("file://") {
            decode_file_uri(base)
        } else {
            Ok(self.resolve_local_path(base))
        }
    }

    fn resolve_local_path(&self, raw: &str) -> PathBuf {
        let p = Path::new(raw);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            self.cwd.join(p)
        }
    }
}

fn is_http_url(s: &str) -> bool {
    s.starts_with("http://") || s.starts_with("https://")
}

fn decode_file_uri(uri: &str) -> Result<PathBuf> {
    let rest = uri
        .strip_prefix("file://")
        .ok_or_else(|| anyhow!("expected file:// URI, got `{uri}`"))?;
    let stripped = rest.strip_prefix("localhost").unwrap_or(rest);
    let decoded = percent_decode(stripped)
        .with_context(|| format!("invalid percent encoding in file URI `{uri}`"))?;
    Ok(PathBuf::from(decoded))
}

fn percent_decode(input: &str) -> Result<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                bail!("truncated percent escape");
            }
            let hi = hex_nibble(bytes[i + 1]).ok_or_else(|| anyhow!("invalid hex nibble"))?;
            let lo = hex_nibble(bytes[i + 2]).ok_or_else(|| anyhow!("invalid hex nibble"))?;
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).context("percent-decoded file URI is not valid UTF-8")
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn sha256_cache_key(target: &str, headers: &BTreeMap<String, String>) -> String {
    let mut hasher = Sha256::new();
    hasher.update(target.as_bytes());
    for (k, v) in headers {
        hasher.update(b"\n");
        hasher.update(k.as_bytes());
        hasher.update(b":");
        hasher.update(v.as_bytes());
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{b:02x}");
    }
    hex
}

fn parse_catalog_json(raw: &str) -> Result<Vec<RegistryItem>> {
    if let Ok(registry) = serde_json::from_str::<Registry>(raw) {
        registry.validate()?;
        return Ok(registry.items);
    }
    let items: Vec<RegistryItem> = serde_json::from_str(raw)?;
    for item in &items {
        item.validate()?;
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use shadcn_dioxus_schema::RegistryItemType;
    use tempfile::TempDir;

    #[test]
    fn fetches_from_local_dir_file_uri_direct_json_and_caches() {
        let dir = TempDir::new().unwrap();
        let styles_dir = dir.path().join("styles/nova");
        fs::create_dir_all(&styles_dir).unwrap();

        let btn = RegistryItem::new("button", RegistryItemType::RegistryUi);
        let btn_json = serde_json::to_string_pretty(&btn).unwrap();
        fs::write(styles_dir.join("button.json"), &btn_json).unwrap();

        let fallback_item = RegistryItem::new("flat-only", RegistryItemType::RegistryUi);
        fs::write(
            dir.path().join("flat-only.json"),
            serde_json::to_string_pretty(&fallback_item).unwrap(),
        )
        .unwrap();

        let catalog = Registry {
            schema: None,
            name: "local-test".to_string(),
            homepage: "https://example.com".to_string(),
            include: None,
            items: vec![btn.clone(), fallback_item.clone()],
            pagination: None,
        };
        fs::write(
            styles_dir.join("registry.json"),
            serde_json::to_string_pretty(&catalog).unwrap(),
        )
        .unwrap();

        let mut cfg = ComponentsJson::default();
        cfg.registries.insert(
            "@local".to_string(),
            RegistryConfigItem::Simple(format!("file://{}/{{name}}.json", dir.path().display())),
        );

        let mut client = RegistryClient::new(
            dir.path(),
            cfg,
            Some(dir.path().to_string_lossy().into_owned()),
            None,
        );

        // Styled path resolution
        let (fetched_btn, _) = client.fetch_item("button").unwrap();
        assert_eq!(fetched_btn.name, "button");
        assert_eq!(client.cache_hits(), 0);

        // Cache hit on second fetch
        let (fetched_btn2, _) = client.fetch_item("button").unwrap();
        assert_eq!(fetched_btn2.name, "button");
        assert_eq!(client.cache_hits(), 1);

        // Flat fallback resolution
        let (fetched_flat, _) = client.fetch_item("flat-only").unwrap();
        assert_eq!(fetched_flat.name, "flat-only");

        // Direct .json path
        let (fetched_direct, _) = client.fetch_item("flat-only.json").unwrap();
        assert_eq!(fetched_direct.name, "flat-only");

        // file:// namespace resolution
        let (fetched_ns, _) = client.fetch_item("@local/flat-only").unwrap();
        assert_eq!(fetched_ns.name, "flat-only");

        // Catalog resolution
        let items = client.fetch_catalog(None).unwrap();
        assert_eq!(items.len(), 2);
    }
}
