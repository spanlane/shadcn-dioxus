use anyhow::{Context, Result};
use shadcn_dioxus_schema::{
    RegistryItemType, RegistryPagination, SearchResultError, SearchResultItem, SearchResults,
    is_valid_namespace,
};

use crate::cli::SearchArgs;
use crate::commands::resolve_cwd;
use crate::config::load_config_or_shadow;
use crate::fetcher::RegistryClient;

/// Executes `shadcn-dioxus search` (alias `list`).
pub fn run(args: SearchArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let (config, _) = load_config_or_shadow(&cwd)?;
    let mut client =
        RegistryClient::new(&cwd, config, args.registry.clone(), args.proxy.clone());

    let type_filter = match args.item_type.as_deref() {
        Some(raw) => Some(parse_registry_item_type(raw)?),
        None => None,
    };
    let query_lower = args
        .query
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .map(str::to_ascii_lowercase);

    let targets: Vec<Option<String>> = if args.registries.is_empty() {
        vec![None]
    } else {
        args.registries.iter().cloned().map(Some).collect()
    };
    let multi_registry = targets.len() > 1;

    let mut matched: Vec<SearchResultItem> = Vec::new();
    let mut errors: Vec<SearchResultError> = Vec::new();

    for target in targets {
        let label = target
            .clone()
            .or_else(|| args.registry.clone())
            .unwrap_or_else(|| "@shadcn".to_string());

        let catalog = match client.fetch_catalog(target.as_deref()) {
            Ok(items) => items,
            Err(err) if multi_registry => {
                errors.push(SearchResultError {
                    registry: label,
                    message: format!("{err:#}"),
                });
                continue;
            }
            Err(err) => return Err(err),
        };

        for item in catalog {
            if let Some(expected_type) = type_filter {
                if item.item_type != expected_type {
                    continue;
                }
            }

            if let Some(ref q) = query_lower {
                let name_hit = item.name.to_ascii_lowercase().contains(q);
                let title_hit = item
                    .title
                    .as_deref()
                    .is_some_and(|t| t.to_ascii_lowercase().contains(q));
                let desc_hit = item
                    .description
                    .as_deref()
                    .is_some_and(|d| d.to_ascii_lowercase().contains(q));
                if !name_hit && !title_hit && !desc_hit {
                    continue;
                }
            }

            let add_command_argument = if is_valid_namespace(&label) && label != "@shadcn" {
                format!("{label}/{}", item.name)
            } else {
                item.name.clone()
            };

            matched.push(SearchResultItem {
                name: item.name,
                title: item.title,
                item_type: Some(item.item_type.as_str().to_string()),
                description: item.description,
                registry: label.clone(),
                add_command_argument,
            });
        }
    }

    let total = matched.len();
    let page: Vec<SearchResultItem> = matched
        .into_iter()
        .skip(args.offset)
        .take(args.limit)
        .collect();
    let has_more = args.offset.saturating_add(page.len()) < total;

    let results = SearchResults {
        pagination: RegistryPagination {
            total,
            offset: args.offset,
            limit: args.limit,
            has_more,
        },
        items: page,
        errors: if errors.is_empty() {
            None
        } else {
            Some(errors)
        },
    };

    if args.json {
        let json = serde_json::to_string_pretty(&results)
            .context("failed to serialize search results")?;
        println!("{json}");
        return Ok(());
    }

    if results.items.is_empty() {
        println!("No matching registry items found.");
        return Ok(());
    }

    println!("{:<24} {:<20} {}", "NAME", "TYPE", "DESCRIPTION");
    for item in &results.items {
        let ty = item.item_type.as_deref().unwrap_or("-");
        let desc = item.description.as_deref().unwrap_or("");
        println!("{:<24} {:<20} {}", item.name, ty, desc);
    }
    println!(
        "\nShowing {} of {} item(s) (offset {}, limit {}, hasMore: {}).",
        results.items.len(),
        results.pagination.total,
        results.pagination.offset,
        results.pagination.limit,
        results.pagination.has_more
    );

    Ok(())
}

fn parse_registry_item_type(raw: &str) -> Result<RegistryItemType> {
    let trimmed = raw.trim();
    let canonical = if trimmed.starts_with("registry:") {
        trimmed.to_string()
    } else {
        format!("registry:{trimmed}")
    };
    serde_json::from_str::<RegistryItemType>(&format!("\"{canonical}\"")).map_err(|_| {
        anyhow::anyhow!(
            "invalid registry item type `{raw}` (expected e.g. `registry:ui`, `registry:lib`, `registry:block`)"
        )
    })
}
