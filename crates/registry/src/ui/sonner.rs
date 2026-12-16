#![forbid(unsafe_code)]

//! Styled Sonner notification toaster (`Toaster`, `SonnerTheme`, `SonnerIcons`)
//! built atop `monoxus::toast` and opting explicitly into `monoxus::compat::toast`.

use std::time::Duration;

use dioxus::prelude::*;
use monoxus::compat::toast::{
    SONNER_DEFAULT_AUTO_DISMISS, SonnerCompat, sonner_default_toast_config,
};
use monoxus::foundation::compose::{merge_props, push_attr_opt};
use monoxus::toast::{
    ToastComputedStyle, ToastManager, ToastStackLayout, normalize_toaster_id, toast_dom_id,
    toast_store_signal, use_toast_store,
};

use crate::icons::{CircleCheck, Info, Loader2, OctagonX, TriangleAlert, X};
use crate::utils::cn2;

pub use monoxus::foundation::overlay::PortalHost;
pub use monoxus::toast::{
    ScopedToaster, ToastActionData, ToastActionEvent, ToastConfig, ToastDirection, ToastId,
    ToastItem, ToastOffset, ToastOptions, ToastPhase, ToastPosition, ToastRuntime, ToastType,
    ToastUpdate, toast, use_toast_runtime, use_toast_runtime_for,
};

pub use shadcn_core::variants::SonnerTheme;

/// Optional per-state icon overrides for [`Toaster`].
///
/// Any omitted (`None`) slot falls back to the bundled Lucide SVG icon from
/// [`crate::icons`].
#[derive(Clone, Default, PartialEq)]
pub struct SonnerIcons {
    pub success: Option<Element>,
    pub info: Option<Element>,
    pub warning: Option<Element>,
    pub error: Option<Element>,
    pub loading: Option<Element>,
    pub close: Option<Element>,
}

/// Properties for [`Toaster`].
#[derive(Props, Clone, PartialEq)]
pub struct ToasterProps {
    /// Color theme (`Light`, `Dark`, or `System` [default]).
    #[props(default)]
    pub theme: SonnerTheme,
    /// Viewport corner placement on screen.
    #[props(default)]
    pub position: ToastPosition,
    /// Whether the toast stack starts expanded by default.
    #[props(default = false)]
    pub expand: bool,
    /// Maximum number of simultaneously visible stacked toasts.
    #[props(default = 3)]
    pub visible_toasts: usize,
    /// Whether to display a dismiss close button on each dismissible toast.
    #[props(default = false)]
    pub close_button: bool,
    /// Enables semantic status palettes (`success`, `info`, `warning`, `error`).
    #[props(default = false)]
    pub rich_colors: bool,
    /// Inverts default toast foreground/background polarity.
    #[props(default = false)]
    pub invert: bool,
    /// Default auto-dismiss duration for newly dispatched toasts (defaults to `4000ms`).
    #[props(default)]
    pub duration: Option<Duration>,
    /// Vertical gap in pixels between stacked toast cards.
    #[props(default = 14.0)]
    pub gap: f64,
    /// Desktop viewport edge offsets.
    #[props(default)]
    pub offset: Option<ToastOffset>,
    /// Mobile viewport edge offsets (`<= 600px`).
    #[props(default)]
    pub mobile_offset: Option<ToastOffset>,
    /// Reading direction (`Auto`, `Ltr`, or `Rtl`).
    #[props(default)]
    pub dir: ToastDirection,
    /// Optional status and close icon overrides.
    #[props(default)]
    pub icons: Option<SonnerIcons>,
    /// Additional CSS classes merged onto the toaster viewport (`<ol>`).
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional CSS classes merged onto each toast card (`<li>`).
    #[props(default, into)]
    pub toast_class: Option<String>,
    /// Additional inline CSS styles appended onto the toaster viewport.
    #[props(default, into)]
    pub style: Option<String>,
    /// Optional toaster isolation identifier (`None` uses the default global `TOAST_STORE`).
    #[props(default, into)]
    pub toaster_id: Option<String>,
    /// Optional portal mount host override for [`monoxus::toast::ToastPortal`].
    #[props(default)]
    pub portal_host: Option<PortalHost>,
    /// Disables portal teleportation when `true` (renders inline).
    #[props(default = false)]
    pub portal_disabled: bool,
    /// Additional HTML attributes forwarded onto the toaster viewport.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[derive(Props, Clone, PartialEq)]
struct SonnerToastCardProps {
    id: ToastId,
    toaster_id: Option<String>,
    toast_type: ToastType,
    phase: ToastPhase,
    index: usize,
    visible: bool,
    expanded: bool,
    dismissible: bool,
    position: ToastPosition,
    test_id: Option<String>,
    computed_style: Option<ToastComputedStyle>,
    content_generation: u64,
    rich_colors: bool,
    invert: bool,
    theme: SonnerTheme,
    toast_class: Option<String>,
    children: Element,
}

#[component]
fn SonnerToastCard(props: SonnerToastCardProps) -> Element {
    let dom_id = toast_dom_id(props.toaster_id.as_deref(), props.id);
    let toast_id = props.id;
    let toaster_id_for_measure = props.toaster_id.clone();
    let initial_gen = use_hook(|| props.content_generation);
    let mut tracked_gen = use_signal(|| props.content_generation);

    if *tracked_gen.peek() != props.content_generation {
        tracked_gen.set(props.content_generation);
    }

    use_effect(move || {
        let current_gen = *tracked_gen.read();
        if current_gen == initial_gen {
            return;
        }
        let dom_id_async = dom_id.clone();
        let tid_async = toaster_id_for_measure.clone();
        spawn(async move {
            let _ = oxidase::frame::next_frame().await;
            if let Some(height) = oxidase::dom::Document::current()
                .and_then(|doc| doc.measure_auto_height(&dom_id_async))
                .filter(|h| h.is_finite() && *h > 0.0)
            {
                let mut store_sig = toast_store_signal(tid_async.as_deref());
                let should_write = {
                    let store = store_sig.peek();
                    store.toasts.iter().any(|t| t.id == toast_id)
                        && store
                            .toast_height(toast_id)
                            .is_none_or(|old| (old - height).abs() > 0.5)
                };
                if should_write {
                    store_sig.write().set_toast_height(toast_id, height);
                }
            }
        });
    });

    let card_class = cn2("cn-toast", props.toast_class.as_deref());
    let card_style = props.computed_style.map(|cs| cs.to_style_string());

    let mut attrs = Vec::with_capacity(9);
    attrs.push(Attribute::new("data-styled", "true", None, false));
    attrs.push(Attribute::new(
        "data-rich-colors",
        if props.rich_colors { "true" } else { "false" },
        None,
        false,
    ));
    attrs.push(Attribute::new(
        "data-invert",
        if props.invert { "true" } else { "false" },
        None,
        false,
    ));
    attrs.push(Attribute::new(
        "data-sonner-theme",
        props.theme.as_str(),
        None,
        false,
    ));
    attrs.push(Attribute::new(
        "data-index",
        props.index.to_string(),
        None,
        false,
    ));
    attrs.push(Attribute::new(
        "data-front",
        if props.index == 0 { "true" } else { "false" },
        None,
        false,
    ));
    attrs.push(Attribute::new(
        "data-visible",
        if props.visible { "true" } else { "false" },
        None,
        false,
    ));
    attrs.push(Attribute::new(
        "data-expanded",
        if props.expanded { "true" } else { "false" },
        None,
        false,
    ));
    push_attr_opt(
        &mut attrs,
        "data-testid",
        props.test_id.filter(|tid| !tid.is_empty()),
    );

    rsx! {
        monoxus::toast::ToastRoot {
            id: props.id,
            toaster_id: props.toaster_id,
            toast_type: props.toast_type,
            phase: props.phase,
            dismissible: props.dismissible,
            position: Some(props.position),
            content_generation: props.content_generation,
            class: card_class,
            style: card_style,
            attributes: attrs,
            {props.children}
        }
    }
}

fn render_status_icon(toast_type: ToastType, icons: Option<&SonnerIcons>) -> Option<Element> {
    match toast_type {
        ToastType::Default => None,
        ToastType::Success => Some(
            icons
                .and_then(|i| i.success.clone())
                .unwrap_or_else(|| rsx! { CircleCheck { class: "size-4" } }),
        ),
        ToastType::Info => Some(
            icons
                .and_then(|i| i.info.clone())
                .unwrap_or_else(|| rsx! { Info { class: "size-4" } }),
        ),
        ToastType::Warning => Some(
            icons
                .and_then(|i| i.warning.clone())
                .unwrap_or_else(|| rsx! { TriangleAlert { class: "size-4" } }),
        ),
        ToastType::Error => Some(
            icons
                .and_then(|i| i.error.clone())
                .unwrap_or_else(|| rsx! { OctagonX { class: "size-4" } }),
        ),
        ToastType::Loading => Some(
            icons
                .and_then(|i| i.loading.clone())
                .unwrap_or_else(|| rsx! { Loader2 { class: "size-4 animate-spin" } }),
        ),
    }
}

fn compose_viewport_style(extra: Option<&str>) -> String {
    const BASE_VARS: &str = "--normal-bg: var(--popover); --normal-text: var(--popover-foreground); --normal-border: var(--border); --border-radius: var(--radius);";
    match extra.map(str::trim).filter(|s| !s.is_empty()) {
        Some(extra) => format!("{BASE_VARS} {extra}"),
        None => BASE_VARS.to_string(),
    }
}

#[derive(Props, Clone, PartialEq)]
struct SonnerViewportsProps {
    toaster_id: Option<String>,
    portal_host: Option<PortalHost>,
    portal_disabled: bool,
    theme: SonnerTheme,
    rich_colors: bool,
    invert: bool,
    icons: Option<SonnerIcons>,
    viewport_class: String,
    viewport_style: String,
    viewport_attrs: Vec<Attribute>,
    toast_class: Option<String>,
}

#[component]
fn SonnerViewports(props: SonnerViewportsProps) -> Element {
    let store_sig = use_toast_store(props.toaster_id.as_deref());
    let store = store_sig.read();
    let is_expanded = store.expanded;
    let default_position = store.config.position;
    let visible_limit = store.config.visible_toasts;
    let close_button_default = store.config.close_button;
    let close_button_aria_label = store.config.close_button_aria_label.clone();
    let gap = store.config.gap;

    let mut positions = store.active_positions();
    if !positions.contains(&default_position) {
        positions.insert(0, default_position);
    }

    let rendered_viewports: Vec<(ToastPosition, Element)> = positions
        .into_iter()
        .map(|pos| {
            let visible_items = store.visible_items_for_position(pos);
            let heights: Vec<f64> = visible_items
                .iter()
                .map(|(item, _)| store.toast_height(item.id).unwrap_or(0.0))
                .collect();
            let computed_styles = ToastStackLayout::compute(&heights, gap, is_expanded);

            let rendered_cards = rsx! {
                {visible_items.into_iter().enumerate().map(|(idx, (item, _))| {
                    let item_id = item.id;
                    let is_visible = idx < visible_limit;
                    let dismissible = item.meta.dismissible != Some(false)
                        && item.toast_type != ToastType::Loading;
                    let item_position = item.meta.position.unwrap_or(pos);
                    let show_close = item.meta.dismissible != Some(false)
                        && item.meta.close_button.unwrap_or(
                            close_button_default && item.toast_type != ToastType::Loading,
                        );
                    let status_icon =
                        render_status_icon(item.toast_type, props.icons.as_ref());
                    let close_icon = props
                        .icons
                        .as_ref()
                        .and_then(|i| i.close.clone())
                        .unwrap_or_else(|| rsx! { X { class: "size-3" } });

                    rsx! {
                        SonnerToastCard {
                            key: "{item_id.0}",
                            id: item_id,
                            toaster_id: props.toaster_id.clone(),
                            toast_type: item.toast_type,
                            phase: item.phase,
                            index: idx,
                            visible: is_visible,
                            expanded: is_expanded,
                            dismissible: dismissible,
                            position: item_position,
                            test_id: item.meta.test_id.clone(),
                            computed_style: computed_styles.get(idx).copied(),
                            content_generation: item.content_generation,
                            rich_colors: props.rich_colors,
                            invert: props.invert,
                            theme: props.theme,
                            toast_class: props.toast_class.clone(),
                            if let Some(ref custom_render) = item.meta.custom_renderer {
                                {custom_render(item_id)}
                            } else {
                                if let Some(icon_el) = status_icon {
                                    div {
                                        "data-icon": "",
                                        {icon_el}
                                    }
                                }
                                div {
                                    "data-content": "",
                                    monoxus::toast::ToastTitle {
                                        "{item.title}"
                                    }
                                    if let Some(ref desc) = item.description {
                                        monoxus::toast::ToastDescription {
                                            "{desc}"
                                        }
                                    }
                                }
                                if let Some(ref action) = item.meta.action {
                                    monoxus::toast::ToastAction {
                                        alt_text: action.alt_text.clone(),
                                        toast_id: Some(item_id),
                                        toaster_id: props.toaster_id.clone(),
                                        auto_dismiss: SONNER_DEFAULT_AUTO_DISMISS,
                                        on_click: action.on_click.map(|cb| {
                                            EventHandler::new(move |evt: MouseEvent| {
                                                let action_evt = ToastActionEvent::new();
                                                cb.call(action_evt.clone());
                                                if action_evt.is_default_prevented() {
                                                    evt.prevent_default();
                                                }
                                            })
                                        }),
                                        "{action.label}"
                                    }
                                }
                                if let Some(ref cancel) = item.meta.cancel {
                                    monoxus::toast::ToastAction {
                                        alt_text: cancel.alt_text.clone(),
                                        toast_id: Some(item_id),
                                        toaster_id: props.toaster_id.clone(),
                                        auto_dismiss: SONNER_DEFAULT_AUTO_DISMISS,
                                        on_click: cancel.on_click.map(|cb| {
                                            EventHandler::new(move |evt: MouseEvent| {
                                                let action_evt = ToastActionEvent::new();
                                                cb.call(action_evt.clone());
                                                if action_evt.is_default_prevented() {
                                                    evt.prevent_default();
                                                }
                                            })
                                        }),
                                        cancel: true,
                                        "{cancel.label}"
                                    }
                                }
                                if show_close {
                                    monoxus::toast::ToastClose {
                                        toast_id: Some(item_id),
                                        toaster_id: props.toaster_id.clone(),
                                        aria_label: Some(close_button_aria_label.clone()),
                                        {close_icon}
                                    }
                                }
                            }
                        }
                    }
                })}
            };
            (pos, rendered_cards)
        })
        .collect();

    rsx! {
        monoxus::toast::ToastPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            toaster_id: props.toaster_id.clone(),
            for (pos, rendered_cards) in rendered_viewports {
                monoxus::toast::ToastViewport {
                    key: "{pos.as_str()}",
                    toaster_id: props.toaster_id.clone(),
                    position: Some(pos),
                    class: props.viewport_class.clone(),
                    style: props.viewport_style.clone(),
                    attributes: props.viewport_attrs.clone(),
                    children: Some(rendered_cards),
                }
            }
        }
    }
}

/// Drop-in Sonner notification toaster rendering stacked toasts with shadcn
/// design tokens, status icons, rich colors, and Blitz-safe transitions via
/// explicit opt-in [`SonnerCompat`] (`duration = 4000ms`, `hotkey = "F8"`,
/// `swipe_threshold = 45.0`, `auto_dismiss = true`).
#[component]
pub fn Toaster(props: ToasterProps) -> Element {
    let resolved_toaster_id = normalize_toaster_id(props.toaster_id.as_deref());
    let mut config = sonner_default_toast_config();
    config.position = props.position;
    config.expand = props.expand;
    config.visible_toasts = props.visible_toasts;
    config.close_button = props.close_button;
    config.gap = props.gap;
    config.dir = props.dir;
    if let Some(duration) = props.duration {
        config.duration = duration;
    }
    if let Some(ref offset) = props.offset {
        config.offset = offset.clone();
    }
    if let Some(ref mobile_offset) = props.mobile_offset {
        config.mobile_offset = mobile_offset.clone();
    }

    let viewport_class = cn2("toaster group", props.class.as_deref());
    let viewport_style = compose_viewport_style(props.style.as_deref());

    let mut base_viewport_attrs = Vec::with_capacity(3);
    base_viewport_attrs.push(Attribute::new(
        "data-sonner-theme",
        props.theme.as_str(),
        None,
        false,
    ));
    if props.rich_colors {
        base_viewport_attrs.push(Attribute::new("data-rich-colors", "true", None, false));
    }
    if props.invert {
        base_viewport_attrs.push(Attribute::new("data-invert", "true", None, false));
    }
    let viewport_attrs = merge_props(base_viewport_attrs, props.attributes);

    // Bind explicit `ToastManager::global()` when `toaster_id` is `None` so
    // `monoxus::toast::ToastProvider` targets the default global `TOAST_STORE`
    // rather than allocating a provider-local isolated store.
    let provider_manager = resolved_toaster_id.is_none().then(ToastManager::global);

    rsx! {
        SonnerCompat {
            monoxus::toast::ToastProvider {
                toast_manager: provider_manager,
                toaster_id: resolved_toaster_id.clone(),
                config: Some(config),
                close_button: Some(props.close_button),
                expand: Some(props.expand),
                SonnerViewports {
                    toaster_id: resolved_toaster_id,
                    portal_host: props.portal_host,
                    portal_disabled: props.portal_disabled,
                    theme: props.theme,
                    rich_colors: props.rich_colors,
                    invert: props.invert,
                    icons: props.icons,
                    viewport_class: viewport_class,
                    viewport_style: viewport_style,
                    viewport_attrs: viewport_attrs,
                    toast_class: props.toast_class,
                }
            }
        }
    }
}

pub use self::{
    SonnerTheme as Theme,
    SonnerIcons as Icons,
    ToastActionData as ActionData,
    ToastActionEvent as ActionEvent,
    ToastConfig as Config,
    ToastDirection as Direction,
    ToastId as Id,
    ToastItem as Item,
    ToastOffset as Offset,
    ToastOptions as Options,
    ToastPhase as Phase,
    ToastPosition as Position,
    ToastRuntime as Runtime,
    ToastType as Type,
    ToastUpdate as Update,
    use_toast_runtime as use_runtime,
    use_toast_runtime_for as use_runtime_for,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sonner_theme_defaults_and_strings() {
        assert_eq!(SonnerTheme::default(), SonnerTheme::System);
        assert_eq!(SonnerTheme::Light.as_str(), "light");
        assert_eq!(SonnerTheme::Dark.as_str(), "dark");
        assert_eq!(SonnerTheme::System.as_str(), "system");
    }

    #[test]
    fn sonner_icons_default_is_all_none() {
        let icons = SonnerIcons::default();
        assert!(icons.success.is_none());
        assert!(icons.info.is_none());
        assert!(icons.warning.is_none());
        assert!(icons.error.is_none());
        assert!(icons.loading.is_none());
        assert!(icons.close.is_none());
    }

    #[test]
    fn sonner_defaults_preserve_compat_contract() {
        let cfg = sonner_default_toast_config();
        assert_eq!(cfg.duration, Duration::from_millis(4000));
        assert_eq!(cfg.hotkey, "F8");
        assert_eq!(cfg.swipe_threshold, 45.0);
        const { assert!(SONNER_DEFAULT_AUTO_DISMISS) };
    }

    #[test]
    fn compose_viewport_style_preserves_design_tokens() {
        let base = compose_viewport_style(None);
        assert!(base.contains("--normal-bg: var(--popover);"));
        assert!(base.contains("--normal-text: var(--popover-foreground);"));
        assert!(base.contains("--normal-border: var(--border);"));
        assert!(base.contains("--border-radius: var(--radius);"));

        let extended = compose_viewport_style(Some("--width: 400px;"));
        assert!(extended.contains("--normal-bg: var(--popover);"));
        assert!(extended.contains("--width: 400px;"));
    }

    #[component]
    fn ToasterMountScenario() -> Element {
        rsx! {
            Toaster {
                theme: SonnerTheme::Dark,
                rich_colors: true,
                close_button: true,
                portal_disabled: true,
                class: "tracking-wide",
            }
        }
    }

    #[test]
    fn toaster_mounts_with_sonner_compat_attrs() {
        let mut dom = VirtualDom::new(ToasterMountScenario);
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);

        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "data-sonner-toaster" && val == "true"
            )),
            "Sonner Toaster must opt into SonnerCompat and emit data-sonner-toaster=true"
        );
    }

    #[test]
    fn sonner_groups_toasts_by_position_and_respects_dynamic_set_position() {
        const TID: &str = "sonner-multi-pos-test";
        let scoped = toast::for_toaster(TID);

        let mut dom = VirtualDom::new(|| {
            rsx! {
                Toaster {
                    toaster_id: TID,
                    portal_disabled: true,
                    position: ToastPosition::BottomRight,
                }
            }
        });
        let mut init_muts = dioxus::core::Mutations::default();
        dom.rebuild(&mut init_muts);

        dom.in_scope(ScopeId::APP, || {
            let _ = scoped.success("Bottom right toast", None);
            let _ = scoped.info(
                "Top left toast",
                Some(ToastOptions {
                    position: Some(ToastPosition::TopLeft),
                    ..Default::default()
                }),
            );
        });
        let mut multi_muts = dioxus::core::Mutations::default();
        dom.render_immediate(&mut multi_muts);

        let positions: Vec<String> = multi_muts
            .edits
            .iter()
            .filter_map(|edit| match edit {
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "data-position" => Some(val.clone()),
                _ => None,
            })
            .collect();
        assert!(
            positions.iter().any(|p| p == "top-left"),
            "expected a top-left viewport/toast in mutations: {positions:?}"
        );
        assert!(
            multi_muts.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute { name, .. } if *name == "data-sonner-toast"
            )),
            "Sonner toast cards must emit data-sonner-toast via SonnerCompat"
        );

        // Dynamic `set_position` updates default viewport position without remounting Toaster.
        dom.in_scope(ScopeId::APP, || {
            scoped.dismiss(None);
            scoped.set_position(ToastPosition::TopCenter);
        });
        let mut dyn_muts = dioxus::core::Mutations::default();
        dom.render_immediate(&mut dyn_muts);
        assert!(
            dyn_muts.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "data-position" && val == "top-center"
            )),
            "expected dynamic set_position(TopCenter) to update viewport data-position"
        );
    }
}
