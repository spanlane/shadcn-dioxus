use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowRight, CornerDownLeft, Search, SquareDashed};
use monoxus::command::{
    CommandEmpty, CommandGroup, CommandGroupHeading, CommandGroupItems, CommandInput, CommandList,
    CommandRoot, CommandViewport,
};
use monoxus::dialog::{
    DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogRoot, DialogTitle,
    DialogTrigger,
};
use shadcn_dioxus::{
    ButtonSize, ButtonVariant, CommandItem, Kbd, KbdGroup, Separator, SeparatorOrientation,
    button_variants,
};
use shadcn_dioxus_schema::STYLE_METADATA;

use crate::components::icons::StyleIcon;
use crate::design_system::use_design_system;
use crate::docs_data::{nav_sections, search_index};
use crate::pages::blocks::ALL_BLOCKS;
use crate::palette::{COLOR_PALETTES, ColorSwatch};
use crate::routes::Route;
use crate::theme::copy_to_clipboard;

const COMMAND_GROUP_HEADING_CLASS: &str =
    "scroll-mt-16 p-3 pb-1 text-xs font-medium text-muted-foreground";
const COMMAND_MENU_ITEM_CLASS: &str = "h-9 rounded-md border border-transparent px-3! font-medium data-selected:border-input data-selected:bg-input/50";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PageNavItem {
    label: &'static str,
    path: &'static str,
    keywords: &'static [&'static str],
}

const PAGE_ITEMS: &[PageNavItem] = &[
    PageNavItem {
        label: "Home",
        path: "/",
        keywords: &["nav", "navigation", "page", "home", "landing", "overview"],
    },
    PageNavItem {
        label: "Docs",
        path: "/docs/installation",
        keywords: &[
            "nav",
            "navigation",
            "page",
            "docs",
            "documentation",
            "installation",
        ],
    },
    PageNavItem {
        label: "Components",
        path: "/docs/components",
        keywords: &["nav", "navigation", "page", "components", "ui", "primitives"],
    },
    PageNavItem {
        label: "Blocks",
        path: "/blocks",
        keywords: &["nav", "navigation", "page", "blocks", "templates", "layouts"],
    },
    PageNavItem {
        label: "Charts",
        path: "/charts/area",
        keywords: &["nav", "navigation", "page", "charts", "graphs", "area"],
    },
    PageNavItem {
        label: "Examples",
        path: "/examples/dashboard",
        keywords: &["nav", "navigation", "page", "examples", "demos", "showcase"],
    },
    PageNavItem {
        label: "Colors",
        path: "/colors",
        keywords: &[
            "nav",
            "navigation",
            "page",
            "colors",
            "palette",
            "tailwind",
            "oklch",
        ],
    },
    PageNavItem {
        label: "Typeset",
        path: "/typeset",
        keywords: &["nav", "navigation", "page", "typeset", "typography", "fonts"],
    },
    PageNavItem {
        label: "Create",
        path: "/create",
        keywords: &[
            "nav",
            "navigation",
            "page",
            "create",
            "theme",
            "customizer",
            "preset",
            "studio",
        ],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SelectedKind {
    Page,
    Style,
    Component,
    Block,
    Color,
}

impl SelectedKind {
    pub(crate) const fn enter_label(self) -> &'static str {
        match self {
            Self::Page | Self::Component => "Go to Page",
            Self::Block => "Go to Block",
            Self::Color => "Copy OKLCH",
            Self::Style => "Open in shadcn/create",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ItemMeta {
    pub(crate) kind: SelectedKind,
    pub(crate) copy_payload: String,
}

fn page_item_value(label: &str) -> String {
    format!("Navigation {label}")
}

fn style_item_value(label: &str, description: &str) -> String {
    format!("Style {label} {description}")
}

fn doc_item_value(_section: &str, title: &str, path: &str) -> String {
    format!("{title} ({path})")
}

fn block_item_value(name: &str) -> String {
    name.to_string()
}

fn color_item_value(palette_name: &str, scale: u16) -> String {
    format!("{palette_name}-{scale}")
}

fn extract_doc_path(value: &str) -> Option<&str> {
    let trimmed = value.trim();
    let without_close = trimmed.strip_suffix(')')?;
    let open_idx = without_close.rfind(" (/docs/")?;
    Some(&without_close[open_idx + 2..])
}

fn component_slug_from_path(path: &str) -> Option<&str> {
    path.strip_prefix("/docs/components/")
        .map(|slug| slug.trim_matches('/'))
        .filter(|slug| !slug.is_empty())
}

fn find_color_by_class(class_name: &str) -> Option<&'static ColorSwatch> {
    let (palette_name, scale_str) = class_name.rsplit_once('-')?;
    let scale: u16 = scale_str.parse().ok()?;
    COLOR_PALETTES
        .iter()
        .find(|palette| palette.name == palette_name)
        .and_then(|palette| palette.swatches.iter().find(|swatch| swatch.scale == scale))
}

fn doc_keywords(path: &str, is_component: bool) -> Vec<String> {
    let mut kws = Vec::new();
    if is_component {
        kws.push("component".to_string());
    }
    if let Some(entry) = search_index().iter().find(|entry| entry.path == path) {
        for kw in entry.keywords {
            if !kws.iter().any(|existing| existing == kw) {
                kws.push((*kw).to_string());
            }
        }
    }
    kws
}

pub(crate) fn resolve_item_meta(value: &str) -> ItemMeta {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.starts_with("Navigation ") {
        return ItemMeta {
            kind: SelectedKind::Page,
            copy_payload: String::new(),
        };
    }

    if trimmed.starts_with("Style ") {
        return ItemMeta {
            kind: SelectedKind::Style,
            copy_payload: String::new(),
        };
    }

    if let Some(path) = extract_doc_path(trimmed) {
        if let Some(slug) = component_slug_from_path(path) {
            return ItemMeta {
                kind: SelectedKind::Component,
                copy_payload: format!("shadcn-dioxus add {slug}"),
            };
        }
        return ItemMeta {
            kind: SelectedKind::Page,
            copy_payload: String::new(),
        };
    }

    if ALL_BLOCKS.iter().any(|block| block.name == trimmed) {
        return ItemMeta {
            kind: SelectedKind::Block,
            copy_payload: format!("shadcn-dioxus add {trimmed}"),
        };
    }

    if find_color_by_class(trimmed).is_some() {
        return ItemMeta {
            kind: SelectedKind::Color,
            copy_payload: trimmed.to_string(),
        };
    }

    ItemMeta {
        kind: SelectedKind::Page,
        copy_payload: String::new(),
    }
}

/// Global command palette (`Cmd/Ctrl+K`, `/`, or header trigger) searching Pages, Styles,
/// Docs/Components, Blocks, and Tailwind Colors.
#[component]
pub fn CommandMenu(#[props(default)] on_open: Option<EventHandler<()>>) -> Element {
    let navigator = use_navigator();
    let ds = use_design_system();
    let mut open = use_signal(|| false);
    let mut active_value = use_signal(String::new);

    #[cfg(target_arch = "wasm32")]
    {
        use std::{cell::RefCell, rc::Rc};
        use wasm_bindgen::{JsCast, closure::Closure};

        let listener_slot = use_hook(|| {
            Rc::new(RefCell::new(
                None::<Closure<dyn FnMut(web_sys::KeyboardEvent)>>,
            ))
        });

        let register_slot = listener_slot.clone();
        use_effect(move || {
            if register_slot.borrow().is_some() {
                return;
            }
            let mut open_sig = open;
            let active_sig = active_value;
            let on_open_cb = on_open;
            let cb = Closure::wrap(Box::new(move |evt: web_sys::KeyboardEvent| {
                let key = evt.key();
                let is_cmd_k = (evt.meta_key() || evt.ctrl_key())
                    && !evt.alt_key()
                    && (key == "k" || key == "K");
                let is_slash =
                    key == "/" && !evt.meta_key() && !evt.ctrl_key() && !evt.alt_key();
                let is_cmd_c = (evt.meta_key() || evt.ctrl_key())
                    && !evt.alt_key()
                    && (key == "c" || key == "C");

                if is_cmd_k {
                    evt.prevent_default();
                    let was_open = open_sig.try_peek().map(|v| *v).unwrap_or(false);
                    let next = !was_open;
                    if next {
                        if let Some(cb) = on_open_cb {
                            cb.call(());
                        }
                    }
                    let _ = open_sig.try_write().map(|mut v| *v = next);
                    return;
                }

                if is_slash && !is_editable_active_element() {
                    evt.prevent_default();
                    let was_open = open_sig.try_peek().map(|v| *v).unwrap_or(false);
                    if !was_open {
                        if let Some(cb) = on_open_cb {
                            cb.call(());
                        }
                    }
                    let _ = open_sig.try_write().map(|mut v| *v = true);
                    return;
                }

                if is_cmd_c {
                    let is_open = open_sig.try_peek().map(|v| *v).unwrap_or(false);
                    if !is_open || has_active_text_selection() {
                        return;
                    }
                    let current_val = active_sig
                        .try_peek()
                        .map(|v| v.clone())
                        .unwrap_or_default();
                    let meta = resolve_item_meta(&current_val);
                    if !meta.copy_payload.is_empty() {
                        evt.prevent_default();
                        copy_to_clipboard(&meta.copy_payload);
                        let _ = open_sig.try_write().map(|mut v| *v = false);
                    }
                }
            }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);

            if let Some(window) = web_sys::window() {
                let _ = window.add_event_listener_with_callback(
                    "keydown",
                    cb.as_ref().unchecked_ref(),
                );
            }
            *register_slot.borrow_mut() = Some(cb);
        });

        let cleanup_slot = listener_slot.clone();
        use_drop(move || {
            if let Some(cb) = cleanup_slot.borrow_mut().take() {
                if let Some(window) = web_sys::window() {
                    let _ = window.remove_event_listener_with_callback(
                        "keydown",
                        cb.as_ref().unchecked_ref(),
                    );
                }
            }
        });
    }

    use_effect(move || {
        if !open() {
            active_value.set(String::new());
        }
    });

    let trigger_class = button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
        Some(
            "relative h-8 w-full justify-start rounded-lg border-none bg-muted pl-3 text-foreground shadow-none transition-colors hover:bg-muted/50 md:w-48 lg:w-40 xl:w-64 dark:bg-card",
        ),
    );

    let active_meta = resolve_item_meta(&active_value());
    let enter_action_label = active_meta.kind.enter_label();
    let copy_payload = active_meta.copy_payload;

    rsx! {
        DialogRoot {
            open: Some(open()),
            on_open_change: move |next| {
                if next {
                    if let Some(cb) = on_open {
                        cb.call(());
                    }
                }
                open.set(next);
            },
            DialogTrigger {
                class: "{trigger_class}",
                "data-slot": "button",
                span { class: "hidden xl:inline-flex", "Search documentation..." }
                span { class: "inline-flex xl:hidden", "Search..." }
            }
            DialogPortal {
                DialogOverlay {
                    class: "fixed inset-0 z-50 bg-black/10 backdrop-blur-xs transition-opacity duration-150 ease-out data-[starting-style]:opacity-0 data-[ending-style]:opacity-0",
                }
                DialogContent {
                    class: "fixed top-[15%] left-1/2 z-50 w-[min(92vw,32rem)] -translate-x-1/2 rounded-xl border-none bg-background bg-clip-padding p-2 pb-11 text-popover-foreground shadow-2xl ring-4 ring-neutral-200/80 outline-hidden sm:max-w-lg dark:bg-neutral-900 dark:ring-neutral-800",
                    DialogTitle { class: "sr-only", "Search documentation..." }
                    DialogDescription { class: "sr-only", "Search for a command to run..." }

                    CommandRoot {
                        should_filter: true,
                        loop_focus: true,
                        label: "Command Menu",
                        on_value_change: move |val| active_value.set(val),
                        class: "flex h-full w-full flex-col overflow-hidden rounded-none bg-transparent",
                        div {
                            "data-slot": "command-input-wrapper",
                            class: "mb-0 flex h-9 items-center gap-2 rounded-md border border-input bg-input/50 px-3",
                            Search {
                                class: "size-4 shrink-0 opacity-50",
                                "aria-hidden": "true",
                            }
                            CommandInput {
                                auto_focus: true,
                                placeholder: "Search documentation...",
                                aria_label: "Search documentation",
                                class: "flex h-9 w-full bg-transparent py-0 text-sm outline-hidden placeholder:text-muted-foreground",
                            }
                        }
                        CommandList {
                            class: "no-scrollbar max-h-[300px] min-h-80 scroll-pt-2 scroll-pb-1.5 overflow-x-hidden overflow-y-auto",
                            CommandViewport {
                                CommandEmpty {
                                    class: "py-12 text-center text-sm text-muted-foreground",
                                    "No results found."
                                }

                                // 1. Pages
                                CommandGroup {
                                    value: "group:pages",
                                    class: "p-0!",
                                    CommandGroupHeading {
                                        class: COMMAND_GROUP_HEADING_CLASS,
                                        "Pages"
                                    }
                                    CommandGroupItems {
                                        for page in PAGE_ITEMS.iter() {
                                            {
                                                let item_val = page_item_value(page.label);
                                                let kws: Vec<String> = page
                                                    .keywords
                                                    .iter()
                                                    .map(|kw| (*kw).to_string())
                                                    .collect();
                                                let target_path = page.path;
                                                rsx! {
                                                    CommandItem {
                                                        key: "{page.path}",
                                                        value: item_val,
                                                        keywords: kws,
                                                        class: COMMAND_MENU_ITEM_CLASS,
                                                        on_select: move |_| {
                                                            open.set(false);
                                                            navigator.push(target_path);
                                                        },
                                                        ArrowRight {
                                                            class: "size-4 shrink-0",
                                                            "aria-hidden": "true",
                                                        }
                                                        "{page.label}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                // 2. Styles
                                CommandGroup {
                                    value: "group:styles",
                                    class: "p-0!",
                                    CommandGroupHeading {
                                        class: COMMAND_GROUP_HEADING_CLASS,
                                        "Styles"
                                    }
                                    CommandGroupItems {
                                        for style in STYLE_METADATA.iter() {
                                            {
                                                let item_val = style_item_value(style.label, style.description);
                                                let kws = vec![
                                                    "style".to_string(),
                                                    "preset".to_string(),
                                                    style.name.to_string(),
                                                    style.label.to_string(),
                                                ];
                                                let style_name = style.name;
                                                let mut ds = ds;
                                                rsx! {
                                                    CommandItem {
                                                        key: "{style.name}",
                                                        value: item_val,
                                                        keywords: kws,
                                                        class: COMMAND_MENU_ITEM_CLASS,
                                                        on_select: move |_| {
                                                            ds.update(|c| c.style = style_name.to_string());
                                                            let cfg = ds.current();
                                                            ds.sync_url(&cfg);
                                                            open.set(false);
                                                            navigator.push(Route::Create {});
                                                        },
                                                        StyleIcon {
                                                            name: style.name.to_string(),
                                                            class: "size-4 shrink-0".to_string(),
                                                        }
                                                        "{style.label}"
                                                        span {
                                                            class: "ml-auto text-xs font-normal text-muted-foreground",
                                                            "Open style in shadcn/create"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                // 3. Docs & Components
                                for section in nav_sections().iter() {
                                    CommandGroup {
                                        key: "{section.title}",
                                        value: format!("group:section:{}", section.title),
                                        class: "p-0!",
                                        CommandGroupHeading {
                                            class: COMMAND_GROUP_HEADING_CLASS,
                                            "{section.title}"
                                        }
                                        CommandGroupItems {
                                            for item in section.items.iter() {
                                                {
                                                    let is_component = component_slug_from_path(item.path).is_some();
                                                    let item_val = doc_item_value(section.title, item.title, item.path);
                                                    let kws = doc_keywords(item.path, is_component);
                                                    let target_path = item.path;
                                                    rsx! {
                                                        CommandItem {
                                                            key: "{item.path}",
                                                            value: item_val,
                                                            keywords: kws,
                                                            class: COMMAND_MENU_ITEM_CLASS,
                                                            on_select: move |_| {
                                                                open.set(false);
                                                                navigator.push(target_path);
                                                            },
                                                            if is_component {
                                                                div {
                                                                    class: "size-4 shrink-0 rounded-full border border-dashed border-muted-foreground",
                                                                }
                                                            } else {
                                                                ArrowRight {
                                                                    class: "size-4 shrink-0",
                                                                    "aria-hidden": "true",
                                                                }
                                                            }
                                                            "{item.title}"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                // 4. Blocks
                                CommandGroup {
                                    value: "group:blocks",
                                    class: "p-0!",
                                    CommandGroupHeading {
                                        class: COMMAND_GROUP_HEADING_CLASS,
                                        "Blocks"
                                    }
                                    CommandGroupItems {
                                        for block in ALL_BLOCKS.iter() {
                                            {
                                                let item_val = block_item_value(block.name);
                                                let kws = vec![
                                                    "block".to_string(),
                                                    block.name.to_string(),
                                                    block.category.to_string(),
                                                    block.description.to_string(),
                                                ];
                                                let target_url = format!("/blocks/{}#{}", block.category, block.name);
                                                rsx! {
                                                    CommandItem {
                                                        key: "{block.name}",
                                                        value: item_val,
                                                        keywords: kws,
                                                        class: COMMAND_MENU_ITEM_CLASS,
                                                        on_select: move |_| {
                                                            open.set(false);
                                                            navigator.push(target_url.clone());
                                                        },
                                                        SquareDashed {
                                                            class: "size-4 shrink-0",
                                                            "aria-hidden": "true",
                                                        }
                                                        span {
                                                            class: "truncate",
                                                            "{block.description}"
                                                        }
                                                        span {
                                                            class: "ml-auto shrink-0 font-mono text-xs font-normal text-muted-foreground tabular-nums",
                                                            "{block.name}"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                // 5. Colors (26 palettes x 11 swatches)
                                for palette in COLOR_PALETTES.iter() {
                                    CommandGroup {
                                        key: "{palette.name}",
                                        value: format!("group:color:{}", palette.name),
                                        class: "p-0!",
                                        CommandGroupHeading {
                                            class: COMMAND_GROUP_HEADING_CLASS,
                                            "{palette.label}"
                                        }
                                        CommandGroupItems {
                                            for swatch in palette.swatches.iter() {
                                                {
                                                    let class_name = color_item_value(palette.name, swatch.scale);
                                                    let oklch = swatch.normalized_oklch();
                                                    let oklch_for_copy = oklch.clone();
                                                    let kws = vec![
                                                        "color".to_string(),
                                                        palette.name.to_string(),
                                                        palette.label.to_string(),
                                                        class_name.clone(),
                                                        oklch.clone(),
                                                    ];
                                                    rsx! {
                                                        CommandItem {
                                                            key: "{class_name}",
                                                            value: class_name.clone(),
                                                            keywords: kws,
                                                            class: COMMAND_MENU_ITEM_CLASS,
                                                            on_select: move |_| {
                                                                copy_to_clipboard(&oklch_for_copy);
                                                                open.set(false);
                                                            },
                                                            div {
                                                                class: "border-ghost aspect-square size-4 shrink-0 rounded-sm",
                                                                style: "background-color: {swatch.hex};",
                                                            }
                                                            "{class_name}"
                                                            span {
                                                                class: "ml-auto font-mono text-xs font-normal text-muted-foreground tabular-nums",
                                                                "{oklch}"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Fixed bottom footer bar
                    div {
                        class: "absolute inset-x-0 bottom-0 z-20 flex h-10 items-center gap-2 rounded-b-xl border-t border-t-neutral-100 bg-neutral-50 px-4 text-xs font-medium text-muted-foreground dark:border-t-neutral-700 dark:bg-neutral-800",
                        div {
                            class: "flex items-center gap-2",
                            Kbd {
                                class: "border bg-background",
                                CornerDownLeft {
                                    class: "size-3",
                                    "aria-hidden": "true",
                                }
                            }
                            "{enter_action_label}"
                        }
                        if !copy_payload.is_empty() {
                            Separator {
                                orientation: SeparatorOrientation::Vertical,
                                class: "h-4! self-center!",
                            }
                            div {
                                class: "flex items-center gap-1.5 truncate",
                                KbdGroup {
                                    Kbd { class: "border bg-background", "⌘" }
                                    Kbd { class: "border bg-background", "C" }
                                }
                                span {
                                    class: "truncate font-mono",
                                    "{copy_payload}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn is_editable_active_element() -> bool {
    use wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        return false;
    };
    let Some(document) = window.document() else {
        return false;
    };
    let Some(el) = document.active_element() else {
        return false;
    };
    let tag = el.tag_name();
    if matches!(tag.as_str(), "INPUT" | "TEXTAREA" | "SELECT") {
        return true;
    }
    el.dyn_ref::<web_sys::HtmlElement>()
        .is_some_and(|html| html.is_content_editable())
}

#[cfg(target_arch = "wasm32")]
fn has_active_text_selection() -> bool {
    use wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        return false;
    };
    if let Some(document) = window.document() {
        if let Some(active) = document.active_element() {
            if let Some(input) = active.dyn_ref::<web_sys::HtmlInputElement>() {
                if let (Ok(Some(start)), Ok(Some(end))) =
                    (input.selection_start(), input.selection_end())
                {
                    if start != end {
                        return true;
                    }
                }
            }
        }
    }
    if let Ok(Some(selection)) = window.get_selection() {
        if !selection.is_collapsed() {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn resolves_metadata_for_pages_styles_docs_components_blocks_and_colors() {
        let page_meta = resolve_item_meta(&page_item_value("Colors"));
        assert_eq!(page_meta.kind, SelectedKind::Page);
        assert_eq!(page_meta.kind.enter_label(), "Go to Page");
        assert!(page_meta.copy_payload.is_empty());

        let style = &STYLE_METADATA[0];
        let style_meta = resolve_item_meta(&style_item_value(style.label, style.description));
        assert_eq!(style_meta.kind, SelectedKind::Style);
        assert_eq!(style_meta.kind.enter_label(), "Open in shadcn/create");
        assert!(style_meta.copy_payload.is_empty());

        let doc_meta = resolve_item_meta(&doc_item_value(
            "Get Started",
            "Installation",
            "/docs/installation",
        ));
        assert_eq!(doc_meta.kind, SelectedKind::Page);
        assert_eq!(doc_meta.kind.enter_label(), "Go to Page");
        assert!(doc_meta.copy_payload.is_empty());

        let comp_meta = resolve_item_meta(&doc_item_value(
            "Components",
            "Button",
            "/docs/components/button",
        ));
        assert_eq!(comp_meta.kind, SelectedKind::Component);
        assert_eq!(comp_meta.kind.enter_label(), "Go to Page");
        assert_eq!(comp_meta.copy_payload, "shadcn-dioxus add button");

        let block_meta = resolve_item_meta(&block_item_value("sidebar-01"));
        assert_eq!(block_meta.kind, SelectedKind::Block);
        assert_eq!(block_meta.kind.enter_label(), "Go to Block");
        assert_eq!(block_meta.copy_payload, "shadcn-dioxus add sidebar-01");

        let color_val = color_item_value("slate", 500);
        let color_meta = resolve_item_meta(&color_val);
        assert_eq!(color_meta.kind, SelectedKind::Color);
        assert_eq!(color_meta.kind.enter_label(), "Copy OKLCH");
        assert_eq!(color_meta.copy_payload, "slate-500");

        let slate_500 = find_color_by_class("slate-500").expect("slate-500 swatch");
        assert_eq!(slate_500.normalized_oklch(), "oklch(0.55 0.04 257)");
    }

    #[test]
    fn all_command_item_values_across_five_groups_are_unique() {
        let mut seen = BTreeSet::new();

        for page in PAGE_ITEMS {
            let val = page_item_value(page.label);
            assert!(seen.insert(val.clone()), "duplicate page value: {val}");
        }
        for style in STYLE_METADATA {
            let val = style_item_value(style.label, style.description);
            assert!(seen.insert(val.clone()), "duplicate style value: {val}");
        }
        for section in nav_sections() {
            for item in section.items {
                let val = doc_item_value(section.title, item.title, item.path);
                assert!(seen.insert(val.clone()), "duplicate doc value: {val}");
            }
        }
        for block in ALL_BLOCKS {
            let val = block_item_value(block.name);
            assert!(seen.insert(val.clone()), "duplicate block value: {val}");
        }
        for palette in COLOR_PALETTES {
            for swatch in palette.swatches {
                let val = color_item_value(palette.name, swatch.scale);
                assert!(seen.insert(val.clone()), "duplicate color value: {val}");
            }
        }
    }
}
