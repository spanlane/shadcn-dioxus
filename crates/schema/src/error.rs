use thiserror::Error;

/// Errors produced while parsing or validating `shadcn-dioxus` schema types.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum SchemaError {
    #[error(
        "invalid registry namespace '{value}': must match ^@[A-Za-z0-9](?:[A-Za-z0-9-_]*[A-Za-z0-9])?$"
    )]
    InvalidNamespace { value: String },

    #[error("registry '{registry}' URL '{url}' must include {{name}} placeholder")]
    MissingNamePlaceholder { registry: String, url: String },

    #[error("registry item file '{path}' of type '{item_type}' requires a target path")]
    InvalidRegistryItemFile { path: String, item_type: String },

    #[error("registry:font item '{item}' requires a font specification")]
    MissingFontSpec { item: String },

    #[error(
        "registry:font item '{item}' has unsupported provider '{provider}' (expected 'google')"
    )]
    InvalidFontProvider { item: String, provider: String },

    #[error("registry item '{item}' author must be at least 2 characters")]
    AuthorTooShort { item: String },

    #[error("registry must define at least one of 'items' or 'include'")]
    InvalidRegistryDefinition,

    #[error("invalid GitHub ref '{git_ref}' in '{address}'")]
    InvalidGitHubRef { address: String, git_ref: String },

    #[error(
        "registry '{registry}' is missing required environment variables: {}",
        missing.join(", ")
    )]
    MissingEnvVars {
        registry: String,
        missing: Vec<String>,
    },

    #[error("registry '{registry}' is not configured")]
    RegistryNotConfigured { registry: String },

    #[error("invalid preset code '{code}'")]
    InvalidPresetCode { code: String },
}
