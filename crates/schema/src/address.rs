use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::config::is_valid_namespace;
use crate::error::SchemaError;

/// Resolved registry item address following exact 5-tier precedence:
/// 1. `Url`
/// 2. `File` (`*.json`)
/// 3. `Namespace` (`@ns/item`)
/// 4. `GitHub` (`owner/repo/item[#ref]`)
/// 5. `Shadcn` (default fallback)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "scheme", rename_all = "lowercase")]
pub enum ItemAddress {
    Url {
        url: String,
    },
    File {
        path: String,
    },
    Namespace {
        namespace: String,
        item: String,
    },
    GitHub {
        owner: String,
        repo: String,
        item: String,
        #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
        git_ref: Option<String>,
    },
    Shadcn {
        item: String,
    },
}

/// Resolved GitHub repository source (`owner/repo[#ref]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GitHubRegistrySource {
    pub owner: String,
    pub repo: String,
    #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
    pub git_ref: Option<String>,
}

/// Returns `true` if `input` is an absolute URL (e.g., `https://...`, `http://...`, `file://...`).
///
/// Single-letter prefixes (such as Windows drive letters `C:\...`) are not treated as URLs.
pub fn is_url(input: &str) -> bool {
    let Some((scheme, rest)) = input.split_once("://") else {
        return false;
    };
    let scheme_bytes = scheme.as_bytes();
    if scheme_bytes.len() < 2 || !scheme_bytes[0].is_ascii_alphabetic() {
        return false;
    }
    if !scheme_bytes
        .iter()
        .all(|&b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
    {
        return false;
    }
    if rest.is_empty()
        || rest
            .chars()
            .any(|c| c.is_whitespace() || (c as u32) <= 0x1f || c == '\x7f')
    {
        return false;
    }
    true
}

/// Returns `true` if `input` refers to a local `.json` file (not a URL).
pub fn is_local_file(input: &str) -> bool {
    input.ends_with(".json") && !is_url(input)
}

/// Parses `@namespace/item` into `(Some("@namespace"), "item")`, or `(None, input)` otherwise.
pub fn parse_namespace_and_item(input: &str) -> (Option<&str>, &str) {
    if !input.starts_with('@') {
        return (None, input);
    }
    let Some((ns, item)) = input.split_once('/') else {
        return (None, input);
    };
    if !item.is_empty() && is_valid_namespace(ns) {
        (Some(ns), item)
    } else {
        (None, input)
    }
}

/// Validates a GitHub owner name against `/^(?!.*--)[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,37}[a-zA-Z0-9])?$/`.
pub fn is_github_owner(owner: &str) -> bool {
    let bytes = owner.as_bytes();
    if bytes.is_empty() || bytes.len() > 39 {
        return false;
    }
    if !bytes[0].is_ascii_alphanumeric() || !bytes[bytes.len() - 1].is_ascii_alphanumeric() {
        return false;
    }
    if owner.contains("--") {
        return false;
    }
    bytes
        .iter()
        .all(|&b| b.is_ascii_alphanumeric() || b == b'-')
}

/// Validates a GitHub repository name against `/^[a-zA-Z0-9._-]+$/` excluding `.` and `..`.
pub fn is_github_repo(repo: &str) -> bool {
    if repo.is_empty() || repo == "." || repo == ".." {
        return false;
    }
    repo.bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Validates a GitHub ref (branch, tag, or commit SHA): non-empty, no leading `-`,
/// no whitespace, and no ASCII control characters.
pub fn is_valid_github_ref(git_ref: &str) -> bool {
    if git_ref.is_empty() || git_ref.starts_with('-') {
        return false;
    }
    !git_ref
        .chars()
        .any(|c| c.is_whitespace() || (c as u32) <= 0x1f || c == '\x7f')
}

/// Resolves an item address string using the 5-tier precedence rules.
///
/// An invalid GitHub `#ref` on a valid `owner/repo/item` returns `Err(SchemaError::InvalidGitHubRef)`
/// and never falls through to `ItemAddress::Shadcn`.
pub fn resolve_item_address(address: &str) -> Result<ItemAddress, SchemaError> {
    if is_url(address) {
        return Ok(ItemAddress::Url {
            url: address.to_string(),
        });
    }

    if is_local_file(address) {
        return Ok(ItemAddress::File {
            path: address.to_string(),
        });
    }

    if let (Some(namespace), item) = parse_namespace_and_item(address) {
        return Ok(ItemAddress::Namespace {
            namespace: namespace.to_string(),
            item: item.to_string(),
        });
    }

    if let Some(github) = resolve_github_item_address(address)? {
        return Ok(github);
    }

    Ok(ItemAddress::Shadcn {
        item: address.to_string(),
    })
}

/// Resolves a GitHub repository registry source of the form `owner/repo[#ref]`.
pub fn resolve_github_registry_source(
    source: &str,
) -> Result<Option<GitHubRegistrySource>, SchemaError> {
    let (path, git_ref) = match source.split_once('#') {
        Some((p, r)) => (p, Some(r)),
        None => (source, None),
    };

    let mut parts = path.split('/');
    let (Some(owner), Some(repo), None) = (parts.next(), parts.next(), parts.next()) else {
        return Ok(None);
    };

    if !is_github_owner(owner) || !is_github_repo(repo) {
        return Ok(None);
    }

    if let Some(r) = git_ref {
        if !is_valid_github_ref(r) {
            return Err(SchemaError::InvalidGitHubRef {
                address: source.to_string(),
                git_ref: r.to_string(),
            });
        }
    }

    Ok(Some(GitHubRegistrySource {
        owner: owner.to_string(),
        repo: repo.to_string(),
        git_ref: git_ref.map(str::to_string),
    }))
}

fn resolve_github_item_address(address: &str) -> Result<Option<ItemAddress>, SchemaError> {
    let (source, git_ref) = match address.split_once('#') {
        Some((s, r)) => (s, Some(r)),
        None => (address, None),
    };

    let parts: Vec<&str> = source.split('/').collect();
    if parts.len() < 3 {
        return Ok(None);
    }

    let owner = parts[0];
    let repo = parts[1];
    if !is_github_owner(owner) || !is_github_repo(repo) {
        return Ok(None);
    }

    let item = parts[2..].join("/");
    if item.is_empty() {
        return Ok(None);
    }

    if let Some(r) = git_ref {
        if !is_valid_github_ref(r) {
            return Err(SchemaError::InvalidGitHubRef {
                address: address.to_string(),
                git_ref: r.to_string(),
            });
        }
    }

    Ok(Some(ItemAddress::GitHub {
        owner: owner.to_string(),
        repo: repo.to_string(),
        item,
        git_ref: git_ref.map(str::to_string),
    }))
}
