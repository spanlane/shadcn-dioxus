use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use shadcn_dioxus_schema::{
    ComponentsJson, ItemAddress, Registry, RegistryConfigItem, RegistryItem, build_registry_headers,
    build_registry_url, expand_env_vars, extract_env_vars, is_valid_namespace,
    resolve_github_registry_source, resolve_item_address, validate_registry_config,
};
use sha2::{Digest, Sha256};

use crate::DEFAULT_REGISTRY_URL;

const DEFAULT_GITHUB_RAW_BASE: &str = "https://raw.githubusercontent.com";

/// Registry client supporting HTTP/HTTPS (`ureq`), `file://` URIs, local directories,
/// and direct `.json` file paths, backed by an in-memory SHA-256 request cache.
#[derive(Debug)]
pub struct RegistryClient {
    cwd: PathBuf,
    config: ComponentsJson,
    registry_override: Option<String>,
    proxy: Option<String>,
    env_overrides: Option<BTreeMap<String, String>>,
    github_raw_base: Option<String>,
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
            env_overrides: None,
            github_raw_base: None,
            cache: HashMap::new(),
            cache_hits: 0,
        }
    }

    /// Configures deterministic environment variable overrides (checked before `std::env::var`).
    pub fn with_env_overrides(mut self, overrides: BTreeMap<String, String>) -> Self {
        self.env_overrides = Some(overrides);
        self
    }

    /// Overrides the GitHub raw content base URL or local directory/file URI (useful for offline tests).
    pub fn with_github_raw_base(mut self, base: impl Into<String>) -> Self {
        self.github_raw_base = Some(base.into());
        self
    }

    /// Fetches raw text from an HTTP(S) URL, `file://` URI, or local path,
    /// reusing the client's proxy configuration and in-memory SHA-256 cache.
    pub fn fetch_text(
        &mut self,
        target: &str,
        headers: &BTreeMap<String, String>,
    ) -> Result<String> {
        self.fetch_url_or_file(target, headers)
    }

    fn lookup_env(&self, key: &str) -> Option<String> {
        if let Some(overrides) = &self.env_overrides
            && let Some(val) = overrides.get(key) {
                return Some(val.clone());
            }
        std::env::var(key).ok()
    }

    pub(crate) fn effective_github_raw_base(&self) -> String {
        self.github_raw_base
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .or_else(|| {
                self.lookup_env("SHADCN_GITHUB_RAW_BASE")
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
            })
            .unwrap_or_else(|| DEFAULT_GITHUB_RAW_BASE.to_string())
            .trim_end_matches('/')
            .to_string()
    }

    pub(crate) fn github_headers(&self) -> BTreeMap<String, String> {
        let mut headers = BTreeMap::new();
        if let Some(token) = self.lookup_env("GITHUB_TOKEN") {
            let trimmed = token.trim();
            if !trimmed.is_empty() {
                headers.insert("Authorization".to_string(), format!("Bearer {trimmed}"));
            }
        }
        headers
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
                if is_builtin_default_namespace(&namespace)
                    && !self.config.registries.contains_key(&namespace)
                {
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
                let raw_base = self.effective_github_raw_base();
                let headers = self.github_headers();
                let styled_url = format!(
                    "{raw_base}/{owner}/{repo}/{branch}/public/r/styles/{}/{item}.json",
                    self.config.style
                );
                if let Ok(raw) = self.fetch_url_or_file(&styled_url, &headers) {
                    (raw, styled_url)
                } else {
                    let flat_url =
                        format!("{raw_base}/{owner}/{repo}/{branch}/public/r/{item}.json");
                    let raw = self.fetch_url_or_file(&flat_url, &headers)?;
                    (raw, flat_url)
                }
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
                if is_builtin_default_namespace(spec)
                    && !self.config.registries.contains_key(spec)
                {
                    let base = self.effective_default_registry();
                    self.fetch_catalog_from_base(&base, &BTreeMap::new())?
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
                    validate_registry_config(spec, &reg_cfg, |k| self.lookup_env(k))
                        .with_context(|| format!("missing env vars for registry `{spec}`"))?;
                    let headers = build_registry_headers(&reg_cfg, |k| self.lookup_env(k));
                    let url = build_registry_url(
                        "registry",
                        &reg_cfg,
                        Some(&self.config.style),
                        |k| self.lookup_env(k),
                    );
                    let idx_url = build_registry_url(
                        "index",
                        &reg_cfg,
                        Some(&self.config.style),
                        |k| self.lookup_env(k),
                    );
                    if let Ok(raw) = self.fetch_url_or_file(&url, &headers) {
                        (raw, url)
                    } else {
                        let raw = self.fetch_url_or_file(&idx_url, &headers)?;
                        (raw, idx_url)
                    }
                }
            }
            Some(spec) => {
                if let Some(gh) = resolve_github_registry_source(spec)
                    .with_context(|| format!("invalid GitHub registry source `{spec}`"))?
                {
                    let branch = gh.git_ref.as_deref().unwrap_or("main");
                    let raw_base = self.effective_github_raw_base();
                    let headers = self.github_headers();
                    let gh_base = format!("{raw_base}/{}/{}/{branch}/public/r", gh.owner, gh.repo);
                    self.fetch_catalog_from_base(&gh_base, &headers)?
                } else {
                    self.fetch_catalog_from_base(spec, &BTreeMap::new())?
                }
            }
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
                self.lookup_env("SHADCN_REGISTRY_URL")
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
        validate_registry_config(namespace, reg_cfg, |k| self.lookup_env(k))
            .with_context(|| format!("missing environment variables for registry `{namespace}`"))?;
        let headers = build_registry_headers(reg_cfg, |k| self.lookup_env(k));
        let url = build_registry_url(item, reg_cfg, Some(&self.config.style), |k| {
            self.lookup_env(k)
        });
        let raw = self.fetch_url_or_file(&url, &headers)?;
        Ok((raw, url))
    }

    fn fetch_from_default_registry(&mut self, item: &str) -> Result<(String, String)> {
        let base = self.effective_default_registry();
        if base.contains("{name}") {
            let reg_cfg = RegistryConfigItem::Simple(base);
            validate_registry_config("@shadcn", &reg_cfg, |k| self.lookup_env(k)).with_context(
                || "missing environment variables for default registry `@shadcn`",
            )?;
            let url = build_registry_url(item, &reg_cfg, Some(&self.config.style), |k| {
                self.lookup_env(k)
            });
            let raw = self.fetch_url_or_file(&url, &BTreeMap::new())?;
            return Ok((raw, url));
        }

        let base = if !extract_env_vars(&base).is_empty() {
            let reg_cfg = RegistryConfigItem::Simple(base.clone());
            validate_registry_config("@shadcn", &reg_cfg, |k| self.lookup_env(k)).with_context(
                || "missing environment variables for default registry `@shadcn`",
            )?;
            expand_env_vars(&base, |k| self.lookup_env(k))
        } else {
            base
        };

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
        let expanded_base = if !extract_env_vars(base).is_empty() {
            let reg_cfg = RegistryConfigItem::Simple(base.to_string());
            validate_registry_config(base, &reg_cfg, |k| self.lookup_env(k))
                .with_context(|| format!("missing environment variables for registry `{base}`"))?;
            expand_env_vars(base, |k| self.lookup_env(k))
        } else {
            base.to_string()
        };
        let base = expanded_base.as_str();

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

fn is_builtin_default_namespace(namespace: &str) -> bool {
    matches!(namespace, "@shadcn" | "@shadcn-dioxus")
}

fn is_http_url(s: &str) -> bool {
    s.starts_with("http://") || s.starts_with("https://")
}

fn decode_file_uri(uri: &str) -> Result<PathBuf> {
    let rest = uri
        .strip_prefix("file://")
        .ok_or_else(|| anyhow!("expected file:// URI, got `{uri}`"))?;
    let without_fragment = rest.split('#').next().unwrap_or(rest);
    let without_query = without_fragment
        .split('?')
        .next()
        .unwrap_or(without_fragment);
    let stripped = without_query
        .strip_prefix("localhost")
        .unwrap_or(without_query);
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

    #[test]
    fn fails_closed_on_missing_env_vars_for_default_registry_and_namespace() {
        let dir = TempDir::new().unwrap();

        // 1. Default registry with {name} template referencing missing env var
        let mut client_tpl = RegistryClient::new(
            dir.path(),
            ComponentsJson::default(),
            Some("https://${MISSING_DEFAULT_HOST}/r/{name}.json".to_string()),
            None,
        )
        .with_env_overrides(BTreeMap::from([(
            "MISSING_DEFAULT_HOST".to_string(),
            String::new(),
        )]));
        let err = client_tpl.fetch_item("button").unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("MISSING_DEFAULT_HOST"), "unexpected error: {msg}");

        // 2. Default registry without {name} referencing missing env var
        let mut client_base = RegistryClient::new(
            dir.path(),
            ComponentsJson::default(),
            Some("https://${MISSING_BASE_DIR}/r".to_string()),
            None,
        )
        .with_env_overrides(BTreeMap::from([(
            "MISSING_BASE_DIR".to_string(),
            String::new(),
        )]));
        let err = client_base.fetch_item("button").unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("MISSING_BASE_DIR"), "unexpected error: {msg}");

        // 3. Namespace registry with missing header/param env var
        let mut cfg = ComponentsJson::default();
        cfg.registries.insert(
            "@private".to_string(),
            RegistryConfigItem::Advanced {
                url: "https://private.example.com/r/{name}.json".to_string(),
                params: Some(BTreeMap::from([(
                    "token".to_string(),
                    "${MISSING_NS_PARAM}".to_string(),
                )])),
                headers: Some(BTreeMap::from([(
                    "Authorization".to_string(),
                    "Bearer ${MISSING_NS_TOKEN}".to_string(),
                )])),
            },
        );
        let mut client_ns = RegistryClient::new(dir.path(), cfg, None, None).with_env_overrides(
            BTreeMap::from([
                ("MISSING_NS_PARAM".to_string(), String::new()),
                ("MISSING_NS_TOKEN".to_string(), String::new()),
            ]),
        );
        let err = client_ns.fetch_item("@private/button").unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("MISSING_NS_PARAM"), "unexpected error: {msg}");
        assert!(msg.contains("MISSING_NS_TOKEN"), "unexpected error: {msg}");
    }

    #[test]
    fn expands_env_overrides_for_default_registry_namespace_and_fetch_text() {
        let dir = TempDir::new().unwrap();
        let sub = dir.path().join("custom-reg");
        fs::create_dir_all(&sub).unwrap();

        let btn = RegistryItem::new("button", RegistryItemType::RegistryUi);
        let btn_json = serde_json::to_string_pretty(&btn).unwrap();
        fs::write(sub.join("button.json"), &btn_json).unwrap();
        fs::write(dir.path().join("doc.md"), "# Button\nHello").unwrap();

        // Non-template default registry with ${REG_SUBDIR}
        let mut client = RegistryClient::new(
            dir.path(),
            ComponentsJson::default(),
            Some("file://${REG_ROOT}/${REG_SUBDIR}".to_string()),
            None,
        )
        .with_env_overrides(BTreeMap::from([
            (
                "REG_ROOT".to_string(),
                dir.path().to_string_lossy().into_owned(),
            ),
            ("REG_SUBDIR".to_string(), "custom-reg".to_string()),
        ]));

        let (fetched, source) = client.fetch_item("button").unwrap();
        assert_eq!(fetched.name, "button");
        assert!(source.ends_with("button.json"));

        // Namespace with env-expanded header and param validated via lookup_env
        let mut cfg = ComponentsJson::default();
        cfg.registries.insert(
            "@acme".to_string(),
            RegistryConfigItem::Advanced {
                url: "file://${REG_ROOT}/${REG_SUBDIR}/{name}.json".to_string(),
                params: None,
                headers: Some(BTreeMap::from([(
                    "Authorization".to_string(),
                    "Bearer ${ACME_TOKEN}".to_string(),
                )])),
            },
        );
        let overrides = BTreeMap::from([
            (
                "REG_ROOT".to_string(),
                dir.path().to_string_lossy().into_owned(),
            ),
            ("REG_SUBDIR".to_string(), "custom-reg".to_string()),
            ("ACME_TOKEN".to_string(), "secret-xyz".to_string()),
        ]);
        let mut ns_client =
            RegistryClient::new(dir.path(), cfg.clone(), None, None).with_env_overrides(overrides);
        let (ns_item, _) = ns_client.fetch_item("@acme/button").unwrap();
        assert_eq!(ns_item.name, "button");

        // Verify header & param expansion using the same lookup
        let reg_cfg = RegistryConfigItem::Advanced {
            url: "https://${HOST}/r/{name}.json".to_string(),
            params: Some(BTreeMap::from([(
                "k".to_string(),
                "${PARAM_KEY}".to_string(),
            )])),
            headers: Some(BTreeMap::from([(
                "Authorization".to_string(),
                "Bearer ${API_TOKEN}".to_string(),
            )])),
        };
        let env_client = RegistryClient::new(dir.path(), ComponentsJson::default(), None, None)
            .with_env_overrides(BTreeMap::from([
                ("HOST".to_string(), "reg.example.test".to_string()),
                ("PARAM_KEY".to_string(), "p123".to_string()),
                ("API_TOKEN".to_string(), "tok456".to_string()),
            ]));
        let built_url = build_registry_url("button", &reg_cfg, Some("nova"), |k| {
            env_client.lookup_env(k)
        });
        let built_headers = build_registry_headers(&reg_cfg, |k| env_client.lookup_env(k));
        assert_eq!(built_url, "https://reg.example.test/r/button.json?k=p123");
        assert_eq!(
            built_headers.get("Authorization").map(String::as_str),
            Some("Bearer tok456")
        );

        // fetch_text reads local/file:// targets with caching
        let text = client.fetch_text("doc.md", &BTreeMap::new()).unwrap();
        assert_eq!(text, "# Button\nHello");
    }

    #[test]
    fn resolves_github_items_and_catalog_offline_with_raw_base_and_token() {
        let dir = TempDir::new().unwrap();
        let main_r = dir.path().join("acme/ui/main/public/r");
        let styled_dir = main_r.join("styles/nova");
        fs::create_dir_all(&styled_dir).unwrap();

        let styled_btn = RegistryItem::new("button", RegistryItemType::RegistryUi);
        fs::write(
            styled_dir.join("button.json"),
            serde_json::to_string_pretty(&styled_btn).unwrap(),
        )
        .unwrap();

        let flat_card = RegistryItem::new("card", RegistryItemType::RegistryUi);
        fs::write(
            main_r.join("card.json"),
            serde_json::to_string_pretty(&flat_card).unwrap(),
        )
        .unwrap();

        let catalog = Registry {
            schema: None,
            name: "acme-ui".to_string(),
            homepage: "https://acme.example.com".to_string(),
            include: None,
            items: vec![styled_btn.clone(), flat_card.clone()],
            pagination: None,
        };
        fs::write(
            styled_dir.join("registry.json"),
            serde_json::to_string_pretty(&catalog).unwrap(),
        )
        .unwrap();

        // Separate branch ref `v2` with flat `index.json`
        let v2_r = dir.path().join("acme/ui/v2/public/r");
        fs::create_dir_all(&v2_r).unwrap();
        let v2_badge = RegistryItem::new("badge", RegistryItemType::RegistryUi);
        fs::write(
            v2_r.join("badge.json"),
            serde_json::to_string_pretty(&v2_badge).unwrap(),
        )
        .unwrap();
        fs::write(
            v2_r.join("index.json"),
            serde_json::to_string_pretty(&vec![v2_badge.clone()]).unwrap(),
        )
        .unwrap();

        let mut client = RegistryClient::new(dir.path(), ComponentsJson::default(), None, None)
            .with_github_raw_base(format!("file://{}", dir.path().display()))
            .with_env_overrides(BTreeMap::from([(
                "GITHUB_TOKEN".to_string(),
                "ghp_testtoken".to_string(),
            )]));

        assert_eq!(
            client.github_headers().get("Authorization").map(String::as_str),
            Some("Bearer ghp_testtoken")
        );

        // Styled item takes precedence over flat
        let (btn, btn_src) = client.fetch_item("acme/ui/button").unwrap();
        assert_eq!(btn.name, "button");
        assert!(btn_src.contains("/styles/nova/button.json"));

        // Flat fallback when styled item does not exist
        let (card, card_src) = client.fetch_item("acme/ui/card").unwrap();
        assert_eq!(card.name, "card");
        assert!(card_src.ends_with("/public/r/card.json"));

        // Explicit #ref item resolution
        let (badge, badge_src) = client.fetch_item("acme/ui/badge#v2").unwrap();
        assert_eq!(badge.name, "badge");
        assert!(badge_src.contains("/acme/ui/v2/public/r/badge.json"));

        // GitHub catalog resolution (default main -> styles/nova/registry.json)
        let main_items = client.fetch_catalog(Some("acme/ui")).unwrap();
        assert_eq!(main_items.len(), 2);

        // GitHub catalog resolution with explicit #ref -> index.json fallback
        let v2_items = client.fetch_catalog(Some("acme/ui#v2")).unwrap();
        assert_eq!(v2_items.len(), 1);
        assert_eq!(v2_items[0].name, "badge");

        // Empty GITHUB_TOKEN omits Authorization header
        let no_token_client =
            RegistryClient::new(dir.path(), ComponentsJson::default(), None, None)
                .with_env_overrides(BTreeMap::from([(
                    "GITHUB_TOKEN".to_string(),
                    "   ".to_string(),
                )]));
        assert!(!no_token_client.github_headers().contains_key("Authorization"));
    }

    #[test]
    fn resolves_shadcn_dioxus_alias_identically_to_shadcn_unless_overridden() {
        let dir = TempDir::new().unwrap();
        let default_dir = dir.path().join("default_reg");
        let styles_dir = default_dir.join("styles/nova");
        fs::create_dir_all(&styles_dir).unwrap();

        let btn = RegistryItem::new("button", RegistryItemType::RegistryUi);
        fs::write(
            styles_dir.join("button.json"),
            serde_json::to_string_pretty(&btn).unwrap(),
        )
        .unwrap();
        let catalog = Registry {
            schema: None,
            name: "default-reg".to_string(),
            homepage: shadcn_dioxus_schema::urls::DEFAULT_SITE_ORIGIN.to_string(),
            include: None,
            items: vec![btn.clone()],
            pagination: None,
        };
        fs::write(
            styles_dir.join("registry.json"),
            serde_json::to_string_pretty(&catalog).unwrap(),
        )
        .unwrap();

        let mut client = RegistryClient::new(
            dir.path(),
            ComponentsJson::default(),
            Some(default_dir.to_string_lossy().into_owned()),
            None,
        );

        let (item_shadcn, src_shadcn) = client.fetch_item("@shadcn/button").unwrap();
        let (item_alias, src_alias) = client.fetch_item("@shadcn-dioxus/button").unwrap();
        assert_eq!(item_shadcn.name, "button");
        assert_eq!(item_alias.name, "button");
        assert_eq!(src_shadcn, src_alias);

        let cat_shadcn = client.fetch_catalog(Some("@shadcn")).unwrap();
        let cat_alias = client.fetch_catalog(Some("@shadcn-dioxus")).unwrap();
        assert_eq!(cat_shadcn, cat_alias);

        // Explicit override in components.json takes precedence for @shadcn-dioxus
        let override_dir = dir.path().join("override_reg");
        fs::create_dir_all(&override_dir).unwrap();
        let mut custom_btn = RegistryItem::new("button", RegistryItemType::RegistryUi);
        custom_btn.title = Some("Overridden Button".to_string());
        fs::write(
            override_dir.join("button.json"),
            serde_json::to_string_pretty(&custom_btn).unwrap(),
        )
        .unwrap();

        let mut cfg = ComponentsJson::default();
        cfg.registries.insert(
            "@shadcn-dioxus".to_string(),
            RegistryConfigItem::Simple(format!("file://{}/{{name}}.json", override_dir.display())),
        );
        let mut override_client = RegistryClient::new(
            dir.path(),
            cfg,
            Some(default_dir.to_string_lossy().into_owned()),
            None,
        );
        let (overridden, _) = override_client.fetch_item("@shadcn-dioxus/button").unwrap();
        assert_eq!(overridden.title.as_deref(), Some("Overridden Button"));
    }
}
