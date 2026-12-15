//! Semantic HTML table primitives with Blitz `:has()` mitigation props.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::utils::cn;

/// Computes the class list for [`TableRow`], adding `"bg-muted/50"` when `expanded` is `true`
/// for Blitz native parity alongside `"has-aria-expanded:bg-muted/50"`.
#[must_use]
pub fn table_row_class(expanded: bool, class: Option<&str>) -> String {
    cn([
        "cn-table-row has-aria-expanded:bg-muted/50",
        if expanded { "bg-muted/50" } else { "" },
        class.unwrap_or_default(),
    ])
}

/// Computes the class list for [`TableHead`], adding `"pe-0"` when `has_checkbox` is `true`
/// for Blitz native parity where `:has([role=checkbox])` is unsupported.
#[must_use]
pub fn table_head_class(has_checkbox: bool, class: Option<&str>) -> String {
    cn([
        "cn-table-head",
        if has_checkbox { "pe-0" } else { "" },
        class.unwrap_or_default(),
    ])
}

/// Computes the class list for [`TableCell`], adding `"pe-0"` when `has_checkbox` is `true`
/// for Blitz native parity where `:has([role=checkbox])` is unsupported.
#[must_use]
pub fn table_cell_class(has_checkbox: bool, class: Option<&str>) -> String {
    cn([
        "cn-table-cell",
        if has_checkbox { "pe-0" } else { "" },
        class.unwrap_or_default(),
    ])
}

/// Properties for [`Table`].
#[derive(Props, Clone, PartialEq)]
pub struct TableProps {
    /// Additional CSS classes merged onto the inner `<table>` element.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional `<table>` and global HTML attributes forwarded to `<table>`.
    #[props(extends = table, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Table sections (`TableHeader`, `TableBody`, `TableFooter`, `TableCaption`).
    #[props(default)]
    pub children: Element,
}

/// Responsive table wrapper (`data-slot="table-container"`) containing a styled `<table>`.
#[component]
pub fn Table(props: TableProps) -> Element {
    let class = cn(["cn-table", props.class.as_deref().unwrap_or_default()]);
    let base = vec![
        Attribute::new("data-slot", "table", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            "data-slot": "table-container",
            class: "cn-table-container",
            table {
                ..merged,
                {props.children}
            }
        }
    }
}

/// Properties for [`TableHeader`].
#[derive(Props, Clone, PartialEq)]
pub struct TableHeaderProps {
    /// Additional CSS classes merged onto `<thead>`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional `<thead>` and global HTML attributes forwarded to `<thead>`.
    #[props(extends = thead, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Header rows.
    #[props(default)]
    pub children: Element,
}

/// Styled `<thead>` section (`data-slot="table-header"`).
#[component]
pub fn TableHeader(props: TableHeaderProps) -> Element {
    let class = cn([
        "cn-table-header",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let base = vec![
        Attribute::new("data-slot", "table-header", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        thead {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`TableBody`].
#[derive(Props, Clone, PartialEq)]
pub struct TableBodyProps {
    /// Additional CSS classes merged onto `<tbody>`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional `<tbody>` and global HTML attributes forwarded to `<tbody>`.
    #[props(extends = tbody, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Data rows.
    #[props(default)]
    pub children: Element,
}

/// Styled `<tbody>` section (`data-slot="table-body"`).
#[component]
pub fn TableBody(props: TableBodyProps) -> Element {
    let class = cn(["cn-table-body", props.class.as_deref().unwrap_or_default()]);
    let base = vec![
        Attribute::new("data-slot", "table-body", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        tbody {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`TableFooter`].
#[derive(Props, Clone, PartialEq)]
pub struct TableFooterProps {
    /// Additional CSS classes merged onto `<tfoot>`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional `<tfoot>` and global HTML attributes forwarded to `<tfoot>`.
    #[props(extends = tfoot, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Summary rows.
    #[props(default)]
    pub children: Element,
}

/// Styled `<tfoot>` section (`data-slot="table-footer"`).
#[component]
pub fn TableFooter(props: TableFooterProps) -> Element {
    let class = cn([
        "cn-table-footer",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let base = vec![
        Attribute::new("data-slot", "table-footer", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        tfoot {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`TableRow`].
#[derive(Props, Clone, PartialEq)]
pub struct TableRowProps {
    /// Explicit Blitz `:has()` fallback for expanded rows. Emits `data-expanded="true"` and
    /// `"bg-muted/50"`.
    #[props(default)]
    pub expanded: bool,
    /// Additional CSS classes merged onto `<tr>`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional `<tr>` and global HTML attributes forwarded to `<tr>`.
    #[props(extends = tr, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Row cells (`TableHead` or `TableCell`).
    #[props(default)]
    pub children: Element,
}

/// Styled `<tr>` row (`data-slot="table-row"`).
#[component]
pub fn TableRow(props: TableRowProps) -> Element {
    let class = table_row_class(props.expanded, props.class.as_deref());
    let mut base = vec![
        Attribute::new("data-slot", "table-row", None, false),
        Attribute::new("class", class, None, false),
    ];
    if props.expanded {
        base.push(Attribute::new("data-expanded", "true", None, false));
    }
    let merged = merge_props(base, props.attributes);

    rsx! {
        tr {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`TableHead`].
#[derive(Props, Clone, PartialEq)]
pub struct TableHeadProps {
    /// Explicit Blitz `:has()` fallback when the header cell contains a selection checkbox.
    /// Emits `"pe-0"`.
    #[props(default)]
    pub has_checkbox: bool,
    /// Additional CSS classes merged onto `<th>`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional `<th>` and global HTML attributes forwarded to `<th>`.
    #[props(extends = th, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Header cell content.
    #[props(default)]
    pub children: Element,
}

/// Styled `<th>` header cell (`data-slot="table-head"`).
#[component]
pub fn TableHead(props: TableHeadProps) -> Element {
    let class = table_head_class(props.has_checkbox, props.class.as_deref());
    let base = vec![
        Attribute::new("data-slot", "table-head", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        th {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`TableCell`].
#[derive(Props, Clone, PartialEq)]
pub struct TableCellProps {
    /// Explicit Blitz `:has()` fallback when the data cell contains a selection checkbox.
    /// Emits `"pe-0"`.
    #[props(default)]
    pub has_checkbox: bool,
    /// Additional CSS classes merged onto `<td>`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional `<td>` and global HTML attributes forwarded to `<td>`.
    #[props(extends = td, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Data cell content.
    #[props(default)]
    pub children: Element,
}

/// Styled `<td>` data cell (`data-slot="table-cell"`).
#[component]
pub fn TableCell(props: TableCellProps) -> Element {
    let class = table_cell_class(props.has_checkbox, props.class.as_deref());
    let base = vec![
        Attribute::new("data-slot", "table-cell", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        td {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`TableCaption`].
#[derive(Props, Clone, PartialEq)]
pub struct TableCaptionProps {
    /// Additional CSS classes merged onto `<caption>`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional `<caption>` and global HTML attributes forwarded to `<caption>`.
    #[props(extends = caption, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Caption text content.
    #[props(default)]
    pub children: Element,
}

/// Styled `<caption>` element (`data-slot="table-caption"`).
#[component]
pub fn TableCaption(props: TableCaptionProps) -> Element {
    let class = cn([
        "cn-table-caption",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let base = vec![
        Attribute::new("data-slot", "table-caption", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        caption {
            ..merged,
            {props.children}
        }
    }
}

pub use self::{
    Table as Root,
    TableProps as RootProps,
    TableHeader as Header,
    TableHeaderProps as HeaderProps,
    TableBody as Body,
    TableBodyProps as BodyProps,
    TableFooter as Footer,
    TableFooterProps as FooterProps,
    TableRow as Row,
    TableRowProps as RowProps,
    TableHead as Head,
    TableHeadProps as HeadProps,
    TableCell as Cell,
    TableCellProps as CellProps,
    TableCaption as Caption,
    TableCaptionProps as CaptionProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_row_class_applies_expanded_fallback() {
        let collapsed = table_row_class(false, None);
        let collapsed_tokens: Vec<&str> = collapsed.split_whitespace().collect();
        assert!(collapsed_tokens.contains(&"has-aria-expanded:bg-muted/50"));
        assert!(!collapsed_tokens.contains(&"bg-muted/50"));

        let expanded = table_row_class(true, None);
        let expanded_tokens: Vec<&str> = expanded.split_whitespace().collect();
        assert!(expanded_tokens.contains(&"has-aria-expanded:bg-muted/50"));
        assert!(expanded_tokens.contains(&"bg-muted/50"));
    }

    #[test]
    fn table_head_and_cell_apply_checkbox_padding_fallback() {
        let head_default = table_head_class(false, None);
        assert!(!head_default.split_whitespace().any(|t| t == "pe-0"));

        let head_checkbox = table_head_class(true, None);
        assert!(head_checkbox.split_whitespace().any(|t| t == "pe-0"));

        let cell_default = table_cell_class(false, None);
        assert!(!cell_default.split_whitespace().any(|t| t == "pe-0"));

        let cell_checkbox = table_cell_class(true, Some("text-end"));
        let tokens: Vec<&str> = cell_checkbox.split_whitespace().collect();
        assert!(tokens.contains(&"pe-0"));
        assert!(tokens.contains(&"text-end"));
    }
}
