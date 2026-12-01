use anyhow::{Context, Result};
use shadcn_dioxus_schema::RegistryItem;

use crate::cli::ViewArgs;
use crate::commands::resolve_cwd;
use crate::config::load_config_or_shadow;
use crate::fetcher::RegistryClient;

/// Executes `shadcn-dioxus view`.
pub fn run(args: ViewArgs) -> Result<()> {
    let cwd = resolve_cwd(args.cwd.as_ref())?;
    let (config, _) = load_config_or_shadow(&cwd)?;
    let mut client = RegistryClient::new(&cwd, config, args.registry, args.proxy);

    let mut items: Vec<RegistryItem> = Vec::with_capacity(args.items.len());
    for specifier in &args.items {
        let (item, _) = client.fetch_item(specifier)?;
        items.push(item);
    }

    let json = serde_json::to_string_pretty(&items).context("failed to serialize registry items")?;
    println!("{json}");

    Ok(())
}
