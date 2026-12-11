#![forbid(unsafe_code)]

//! Composable, collapsible application-shell sidebar primitive family.
//!
//! Exports all 24 compound parts, context hooks (`use_sidebar`, `try_use_sidebar`),
//! state/layout enums, variant helpers, and CSS/cookie/shortcut constants.

#[cfg(not(target_arch = "wasm32"))]
use dioxus::prelude::keyboard_types::{Key, Modifiers};
use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, closure::Closure};

use crate::hooks::use_mobile::use_is_mobile;
use crate::icons::PanelLeft;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::direction::{Direction, use_direction};
use crate::ui::input::Input;
use crate::ui::separator::{Separator, SeparatorOrientation};
use crate::ui::sheet::{Sheet, SheetContent, SheetDescription, SheetHeader, SheetSide, SheetTitle};
use crate::ui::skeleton::Skeleton;
use crate::ui::tooltip::{
    Tooltip, TooltipAlign, TooltipContent, TooltipProvider, TooltipSide, TooltipTrigger,
};
use crate::utils::{cn, cn2};

/// Cookie key used to persist desktop sidebar open/collapsed state on `wasm32`.
pub const SIDEBAR_COOKIE_NAME: &str = "sidebar_state";
/// Cookie max-age in seconds (7 days).
pub const SIDEBAR_COOKIE_MAX_AGE: u64 = 60 * 60 * 24 * 7;
/// Default desktop expanded width CSS custom property value.
pub const SIDEBAR_WIDTH: &str = "16rem";
/// Default mobile sheet width CSS custom property value.
pub const SIDEBAR_WIDTH_MOBILE: &str = "18rem";
/// Default icon-collapsed desktop width CSS custom property value.
pub const SIDEBAR_WIDTH_ICON: &str = "3rem";
/// Keyboard shortcut key paired with `Cmd` / `Ctrl` to toggle the sidebar.
pub const SIDEBAR_KEYBOARD_SHORTCUT: &str = "b";

const SKELETON_WIDTHS: &[&str] = &["70%", "55%", "85%", "62%", "78%"];

const SIDEBAR_MENU_BUTTON_BASE_CLASS: &str = "cn-sidebar-menu-button peer/menu-button group/menu-button flex w-full items-center overflow-hidden outline-hidden disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50 [&_svg]:size-4 [&_svg]:shrink-0 [&>span:last-child]:truncate";

/// Expanded or collapsed visual state of a [`Sidebar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarState {
    Expanded,
    Collapsed,
}

impl SidebarState {
    /// Returns the canonical `data-state` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Expanded => "expanded",
            Self::Collapsed => "collapsed",
        }
    }
}

/// Edge of the viewport to which [`Sidebar`] attaches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}

impl SidebarSide {
    /// Returns the canonical `data-side` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    /// Converts this sidebar edge into the matching [`SheetSide`] for mobile drawers.
    #[must_use]
    pub const fn to_sheet_side(self) -> SheetSide {
        match self {
            Self::Left => SheetSide::Left,
            Self::Right => SheetSide::Right,
        }
    }
}

/// Visual presentation variant for [`Sidebar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarVariant {
    #[default]
    Sidebar,
    Floating,
    Inset,
}

impl SidebarVariant {
    /// Returns the canonical `data-variant` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sidebar => "sidebar",
            Self::Floating => "floating",
            Self::Inset => "inset",
        }
    }
}

/// Collapse behavior for [`Sidebar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarCollapsible {
    #[default]
    Offcanvas,
    Icon,
    None,
}

impl SidebarCollapsible {
    /// Returns the canonical `data-collapsible` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Offcanvas => "offcanvas",
            Self::Icon => "icon",
            Self::None => "none",
        }
    }
}

/// Visual style variants for [`SidebarMenuButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarMenuButtonVariant {
    #[default]
    Default,
    Outline,
}

impl SidebarMenuButtonVariant {
    /// Returns the canonical variant string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
        }
    }

    /// Returns the `.cn-*` style marker class for this variant.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-sidebar-menu-button-variant-default",
            Self::Outline => "cn-sidebar-menu-button-variant-outline",
        }
    }
}

/// Size variants for [`SidebarMenuButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarMenuButtonSize {
    #[default]
    Default,
    Sm,
    Lg,
}

impl SidebarMenuButtonSize {
    /// Returns the canonical `data-size` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Lg => "lg",
        }
    }

    /// Returns the `.cn-*` style marker class for this size.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-sidebar-menu-button-size-default",
            Self::Sm => "cn-sidebar-menu-button-size-sm",
            Self::Lg => "cn-sidebar-menu-button-size-lg",
        }
    }
}

/// Size variants for [`SidebarMenuSubButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarMenuSubButtonSize {
    Sm,
    #[default]
    Md,
}

impl SidebarMenuSubButtonSize {
    /// Returns the canonical `data-size` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
        }
    }
}

/// Computes the merged Tailwind class list for a [`SidebarMenuButton`].
#[must_use]
pub fn sidebar_menu_button_variants(
    variant: SidebarMenuButtonVariant,
    size: SidebarMenuButtonSize,
    class: Option<&str>,
) -> String {
    cn([
        SIDEBAR_MENU_BUTTON_BASE_CLASS,
        variant.cn_class(),
        size.cn_class(),
        class.unwrap_or_default(),
    ])
}

/// Reactive sidebar state and actions shared by all descendant sidebar parts.
#[derive(Clone, Copy, PartialEq)]
pub struct SidebarContext {
    controlled_open: Signal<Option<bool>>,
    internal_open: Signal<bool>,
    on_open_change: Signal<Option<EventHandler<bool>>>,
    open_mobile: Signal<bool>,
    is_mobile: Signal<bool>,
}

impl SidebarContext {
    /// Returns whether the desktop sidebar is currently open.
    #[must_use]
    pub fn open(&self) -> bool {
        self.controlled_open
            .read()
            .unwrap_or_else(|| *self.internal_open.read())
    }

    /// Returns [`SidebarState::Expanded`] when open and [`SidebarState::Collapsed`] otherwise.
    #[must_use]
    pub fn state(&self) -> SidebarState {
        if self.open() {
            SidebarState::Expanded
        } else {
            SidebarState::Collapsed
        }
    }

    /// Updates the desktop sidebar open state and persists the cookie on `wasm32`.
    pub fn set_open(&mut self, value: bool) {
        if self.controlled_open.peek().is_none() {
            self.internal_open.set(value);
        }
        if let Some(callback) = *self.on_open_change.read() {
            callback.call(value);
        }
        persist_sidebar_cookie(value);
    }

    /// Returns whether the mobile sheet sidebar is currently open.
    #[must_use]
    pub fn open_mobile(&self) -> bool {
        *self.open_mobile.read()
    }

    /// Updates the mobile sheet sidebar open state.
    pub fn set_open_mobile(&mut self, value: bool) {
        self.open_mobile.set(value);
    }

    /// Returns whether the current viewport is below the mobile breakpoint.
    #[must_use]
    pub fn is_mobile(&self) -> bool {
        *self.is_mobile.read()
    }

    /// Toggles the mobile sheet on mobile viewports, or the desktop sidebar otherwise.
    pub fn toggle_sidebar(&mut self) {
        if self.is_mobile() {
            let next = !self.open_mobile();
            self.set_open_mobile(next);
        } else {
            let next = !self.open();
            self.set_open(next);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct SidebarSideContext {
    side: Signal<SidebarSide>,
    dir: Signal<Option<Direction>>,
}

#[must_use]
fn parse_sidebar_dir(dir: Option<&str>) -> Option<Direction> {
    match dir.map(str::trim) {
        Some(v) if v.eq_ignore_ascii_case("rtl") => Some(Direction::Rtl),
        Some(v) if v.eq_ignore_ascii_case("ltr") => Some(Direction::Ltr),
        _ => None,
    }
}

#[must_use]
const fn resolve_sidebar_tooltip_side(side: SidebarSide, dir: Direction) -> TooltipSide {
    match (side, dir) {
        (SidebarSide::Left, Direction::Ltr) | (SidebarSide::Right, Direction::Rtl) => {
            TooltipSide::Right
        }
        (SidebarSide::Right, Direction::Ltr) | (SidebarSide::Left, Direction::Rtl) => {
            TooltipSide::Left
        }
    }
}

/// Returns the enclosing [`SidebarContext`] if called inside a [`SidebarProvider`].
#[must_use]
pub fn try_use_sidebar() -> Option<SidebarContext> {
    try_use_context::<SidebarContext>()
}

/// Returns the enclosing [`SidebarContext`].
///
/// # Panics
///
/// Panics if called outside a [`SidebarProvider`].
#[must_use]
pub fn use_sidebar() -> SidebarContext {
    try_use_sidebar().expect("use_sidebar must be used within a SidebarProvider.")
}

fn persist_sidebar_cookie(open: bool) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window()
            && let Some(document) = window.document()
            && let Ok(html_doc) = document.dyn_into::<web_sys::HtmlDocument>()
        {
            let cookie =
                format!("{SIDEBAR_COOKIE_NAME}={open}; path=/; max-age={SIDEBAR_COOKIE_MAX_AGE}");
            let _ = html_doc.set_cookie(&cookie);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = open;
    }
}

fn merge_inline_style(base: &str, extra: Option<&str>) -> String {
    match extra.map(str::trim).filter(|s| !s.is_empty()) {
        Some(extra) => {
            if base.ends_with(';') {
                format!("{base} {extra}")
            } else {
                format!("{base}; {extra}")
            }
        }
        None => base.to_string(),
    }
}

fn resolve_skeleton_width(width: Option<&str>, seed: Option<usize>) -> String {
    if let Some(custom) = width.map(str::trim).filter(|s| !s.is_empty()) {
        return custom.to_string();
    }
    let idx = seed.unwrap_or(0) % SKELETON_WIDTHS.len();
    SKELETON_WIDTHS[idx].to_string()
}

#[cfg(target_arch = "wasm32")]
struct SidebarKeydownListener {
    window: web_sys::Window,
    callback: Closure<dyn FnMut(web_sys::KeyboardEvent)>,
}

/// Properties for [`SidebarProvider`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarProviderProps {
    /// Initial desktop open state when uncontrolled.
    #[props(default = true)]
    pub default_open: bool,
    /// Controlled desktop open state.
    #[props(default)]
    pub open: Option<bool>,
    /// Callback invoked when desktop open state changes.
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    /// Blitz `:has()` fallback: applies `bg-sidebar` to the wrapper when using [`SidebarVariant::Inset`].
    #[props(default = false)]
    pub has_inset: bool,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional inline CSS declarations merged with `--sidebar-width` variables.
    #[props(default, into)]
    pub style: Option<String>,
    /// Additional global HTML attributes forwarded onto the wrapper `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Application shell content.
    #[props(default)]
    pub children: Element,
}

/// Root provider managing desktop/mobile sidebar state, `Cmd/Ctrl+B` shortcut,
/// cookie persistence, CSS width custom properties, and [`TooltipProvider`].
#[component]
pub fn SidebarProvider(props: SidebarProviderProps) -> Element {
    let is_mobile = use_is_mobile();
    let open_mobile = use_signal(|| false);
    let internal_open = use_signal(|| props.default_open);
    let mut controlled_open = use_signal(|| props.open);
    let mut on_open_change = use_signal(|| props.on_open_change);

    if *controlled_open.peek() != props.open {
        controlled_open.set(props.open);
    }
    if *on_open_change.peek() != props.on_open_change {
        on_open_change.set(props.on_open_change);
    }

    let ctx = use_context_provider(|| SidebarContext {
        controlled_open,
        internal_open,
        on_open_change,
        open_mobile,
        is_mobile,
    });

    let mut alive = use_hook(|| CopyValue::new(true));
    #[cfg(target_arch = "wasm32")]
    let mut keydown_slot: CopyValue<Option<SidebarKeydownListener>> =
        use_hook(|| CopyValue::new(None));

    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        if keydown_slot.try_read().is_ok_and(|slot| slot.is_none())
            && let Some(window) = web_sys::window()
        {
            let mut ctx_for_key = ctx;
            let cb = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
                move |event: web_sys::KeyboardEvent| {
                    if !alive.try_read().is_ok_and(|a| *a) {
                        return;
                    }
                    if event.key().eq_ignore_ascii_case(SIDEBAR_KEYBOARD_SHORTCUT)
                        && (event.meta_key() || event.ctrl_key())
                    {
                        event.prevent_default();
                        ctx_for_key.toggle_sidebar();
                    }
                },
            );
            let _ = window.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
            keydown_slot.set(Some(SidebarKeydownListener {
                window,
                callback: cb,
            }));
        }
    });

    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        #[cfg(target_arch = "wasm32")]
        if let Ok(mut slot) = keydown_slot.try_write()
            && let Some(listener) = slot.take()
        {
            let _ = listener.window.remove_event_listener_with_callback(
                "keydown",
                listener.callback.as_ref().unchecked_ref(),
            );
        }
    });

    let merged_class = cn([
        "group/sidebar-wrapper flex min-h-svh w-full has-data-[variant=inset]:bg-sidebar",
        if props.has_inset { "bg-sidebar" } else { "" },
        props.class.as_deref().unwrap_or_default(),
    ]);
    let base_style =
        format!("--sidebar-width: {SIDEBAR_WIDTH}; --sidebar-width-icon: {SIDEBAR_WIDTH_ICON};");
    let merged_style = merge_inline_style(&base_style, props.style.as_deref());

    let base_attrs = vec![
        Attribute::new("data-slot", "sidebar-wrapper", None, false),
        Attribute::new("class", merged_class, None, false),
        Attribute::new("style", merged_style, None, false),
    ];
    let merged = merge_props(base_attrs, props.attributes);

    #[cfg(not(target_arch = "wasm32"))]
    let mut ctx_for_root_key = ctx;

    rsx! {
        TooltipProvider {
            delay_duration: 0,
            div {
                onkeydown: move |evt: KeyboardEvent| {
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let mods = evt.modifiers();
                        let is_shortcut = (mods.contains(Modifiers::META)
                            || mods.contains(Modifiers::CONTROL))
                            && matches!(
                                evt.key(),
                                Key::Character(ref ch)
                                    if ch.eq_ignore_ascii_case(SIDEBAR_KEYBOARD_SHORTCUT)
                            );
                        if is_shortcut {
                            evt.prevent_default();
                            ctx_for_root_key.toggle_sidebar();
                        }
                    }
                    #[cfg(target_arch = "wasm32")]
                    {
                        let _ = evt;
                    }
                },
                ..merged,
                {props.children}
            }
        }
    }
}

/// Properties for [`Sidebar`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarProps {
    /// Edge of the viewport where the sidebar renders.
    #[props(default)]
    pub side: SidebarSide,
    /// Visual presentation variant (`sidebar`, `floating`, or `inset`).
    #[props(default)]
    pub variant: SidebarVariant,
    /// Collapse mode (`offcanvas`, `icon`, or `none`).
    #[props(default)]
    pub collapsible: SidebarCollapsible,
    /// Optional explicit text direction (`"ltr"` / `"rtl"`).
    #[props(default, into)]
    pub dir: Option<String>,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto the sidebar container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Sidebar body content.
    #[props(default)]
    pub children: Element,
}

/// Responsive sidebar shell that renders a fixed desktop panel or a mobile [`Sheet`].
#[component]
pub fn Sidebar(props: SidebarProps) -> Element {
    let mut ctx = use_sidebar();
    let parsed_dir = parse_sidebar_dir(props.dir.as_deref());
    let mut side_sig = use_signal(|| props.side);
    if *side_sig.peek() != props.side {
        side_sig.set(props.side);
    }
    let mut dir_sig = use_signal(|| parsed_dir);
    if *dir_sig.peek() != parsed_dir {
        dir_sig.set(parsed_dir);
    }
    use_context_provider(|| SidebarSideContext {
        side: side_sig,
        dir: dir_sig,
    });

    if props.collapsible == SidebarCollapsible::None {
        let merged_class = cn([
            "flex h-full w-(--sidebar-width) flex-col bg-sidebar text-sidebar-foreground",
            props.class.as_deref().unwrap_or_default(),
        ]);
        let mut base = vec![
            Attribute::new("data-slot", "sidebar", None, false),
            Attribute::new("class", merged_class, None, false),
        ];
        if let Some(dir) = props.dir {
            base.push(Attribute::new("dir", dir, None, false));
        }
        let merged = merge_props(base, props.attributes);

        return rsx! {
            div {
                ..merged,
                {props.children}
            }
        };
    }

    if ctx.is_mobile() {
        let mut sheet_attrs = vec![
            Attribute::new("data-sidebar", "sidebar", None, false),
            Attribute::new("data-slot", "sidebar", None, false),
            Attribute::new("data-mobile", "true", None, false),
        ];
        if let Some(dir) = props.dir {
            sheet_attrs.push(Attribute::new("dir", dir, None, false));
        }
        let merged_sheet_attrs = merge_props(sheet_attrs, props.attributes);
        let sheet_class = cn([
            "data-[side=left]:w-(--sidebar-width) data-[side=right]:w-(--sidebar-width) bg-sidebar p-0 text-sidebar-foreground [&>button]:hidden",
            props.class.as_deref().unwrap_or_default(),
        ]);

        return rsx! {
            Sheet {
                open: ctx.open_mobile(),
                on_open_change: move |next| ctx.set_open_mobile(next),
                SheetContent {
                    side: props.side.to_sheet_side(),
                    show_close_button: false,
                    class: sheet_class,
                    style: format!("--sidebar-width: {SIDEBAR_WIDTH_MOBILE};"),
                    attributes: merged_sheet_attrs,
                    SheetHeader {
                        class: "sr-only",
                        SheetTitle { "Sidebar" }
                        SheetDescription { "Displays the mobile sidebar." }
                    }
                    div {
                        class: "flex h-full w-full flex-col",
                        {props.children}
                    }
                }
            }
        };
    }

    let state = ctx.state();
    let collapsible_attr = if state == SidebarState::Collapsed {
        props.collapsible.as_str()
    } else {
        ""
    };
    let is_floating_or_inset = matches!(
        props.variant,
        SidebarVariant::Floating | SidebarVariant::Inset
    );

    let gap_class = cn([
        "cn-sidebar-gap relative w-(--sidebar-width) bg-transparent",
        "group-data-[collapsible=offcanvas]:w-0",
        "group-data-[side=right]:rotate-180",
        if is_floating_or_inset {
            "group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4)))]"
        } else {
            "group-data-[collapsible=icon]:w-(--sidebar-width-icon)"
        },
    ]);

    let container_class = cn([
        "fixed inset-y-0 z-10 hidden h-svh w-(--sidebar-width) transition-[left,right,width] duration-200 ease-linear data-[side=left]:left-0 data-[side=left]:group-data-[collapsible=offcanvas]:left-[calc(var(--sidebar-width)*-1)] data-[side=right]:right-0 data-[side=right]:group-data-[collapsible=offcanvas]:right-[calc(var(--sidebar-width)*-1)] md:flex",
        if is_floating_or_inset {
            "p-2 group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4))+2px)]"
        } else {
            "group-data-[collapsible=icon]:w-(--sidebar-width-icon) group-data-[side=left]:border-r group-data-[side=right]:border-l"
        },
        props.class.as_deref().unwrap_or_default(),
    ]);

    let mut container_base = vec![
        Attribute::new("data-slot", "sidebar-container", None, false),
        Attribute::new("data-side", props.side.as_str(), None, false),
        Attribute::new("class", container_class, None, false),
    ];
    if let Some(dir) = props.dir {
        container_base.push(Attribute::new("dir", dir, None, false));
    }
    let container_attrs = merge_props(container_base, props.attributes);

    rsx! {
        div {
            class: "group peer hidden text-sidebar-foreground md:block",
            "data-state": state.as_str(),
            "data-collapsible": collapsible_attr,
            "data-variant": props.variant.as_str(),
            "data-side": props.side.as_str(),
            "data-slot": "sidebar",
            div {
                "data-slot": "sidebar-gap",
                class: "{gap_class}",
            }
            div {
                ..container_attrs,
                div {
                    "data-sidebar": "sidebar",
                    "data-slot": "sidebar-inner",
                    class: "cn-sidebar-inner flex size-full flex-col",
                    {props.children}
                }
            }
        }
    }
}

/// Properties for [`SidebarTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarTriggerProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Optional click callback invoked before toggling the sidebar.
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    /// Disables the trigger button when `true`.
    #[props(default = false)]
    pub disabled: bool,
    /// Additional global HTML attributes forwarded onto the underlying [`Button`].
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Icon button that toggles the enclosing [`Sidebar`].
#[component]
pub fn SidebarTrigger(props: SidebarTriggerProps) -> Element {
    let mut ctx = use_sidebar();
    let merged_class = props.class.as_deref().map(|c| cn([c]));
    let attributes = merge_props(
        vec![
            Attribute::new("data-sidebar", "trigger", None, false),
            Attribute::new("data-slot", "sidebar-trigger", None, false),
        ],
        props.attributes,
    );
    let user_on_click = props.on_click;

    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            class: merged_class,
            disabled: props.disabled,
            on_click: move |evt: MouseEvent| {
                if let Some(cb) = user_on_click {
                    cb.call(evt);
                }
                ctx.toggle_sidebar();
            },
            attributes: attributes,
            PanelLeft { class: "cn-rtl-flip" }
            span { class: "sr-only", "Toggle Sidebar" }
        }
    }
}

/// Properties for [`SidebarRail`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarRailProps {
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Optional click callback invoked before toggling the sidebar.
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    /// Additional global HTML attributes forwarded onto the `<button>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Edge-mounted resize/toggle rail for [`Sidebar`].
#[component]
pub fn SidebarRail(props: SidebarRailProps) -> Element {
    let mut ctx = use_sidebar();
    let merged_class = cn([
        "cn-sidebar-rail absolute inset-y-0 z-20 hidden w-4 transition-all ease-linear group-data-[side=left]:-right-4 group-data-[side=right]:left-0 after:absolute after:inset-y-0 after:start-1/2 after:w-[2px] sm:flex ltr:-translate-x-1/2 rtl:-translate-x-1/2",
        "in-data-[side=left]:cursor-w-resize in-data-[side=right]:cursor-e-resize",
        "[[data-side=left][data-state=collapsed]_&]:cursor-e-resize [[data-side=right][data-state=collapsed]_&]:cursor-w-resize",
        "group-data-[collapsible=offcanvas]:translate-x-0 group-data-[collapsible=offcanvas]:after:left-full hover:group-data-[collapsible=offcanvas]:bg-sidebar",
        "[[data-side=left][data-collapsible=offcanvas]_&]:-right-2",
        "[[data-side=right][data-collapsible=offcanvas]_&]:-left-2",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let base = vec![
        Attribute::new("type", "button", None, false),
        Attribute::new("data-sidebar", "rail", None, false),
        Attribute::new("data-slot", "sidebar-rail", None, false),
        Attribute::new("aria-label", "Toggle Sidebar", None, false),
        Attribute::new("tabindex", "-1", None, false),
        Attribute::new("title", "Toggle Sidebar", None, false),
        Attribute::new("class", merged_class, None, false),
    ];
    let merged = merge_props(base, props.attributes);
    let user_on_click = props.on_click;

    rsx! {
        button {
            onclick: move |evt: MouseEvent| {
                if let Some(cb) = user_on_click {
                    cb.call(evt);
                }
                ctx.toggle_sidebar();
            },
            ..merged,
        }
    }
}

/// Properties for [`SidebarInset`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarInsetProps {
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto `<main>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Main content area children.
    #[props(default)]
    pub children: Element,
}

/// Main content container paired with [`Sidebar`].
#[component]
pub fn SidebarInset(props: SidebarInsetProps) -> Element {
    let merged_class = cn2(
        "cn-sidebar-inset relative flex w-full flex-1 flex-col",
        props.class.as_deref(),
    );
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-inset", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        main {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`SidebarInput`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarInputProps {
    /// Optional explicit element `id`.
    #[props(default, into)]
    pub id: Option<String>,
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Optional HTML `<input>` type attribute.
    #[props(default, into)]
    pub r#type: Option<String>,
    /// Additional `<input>` and global HTML attributes forwarded onto [`Input`].
    #[props(extends = input, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Search or filter input styled for inside a [`Sidebar`].
#[component]
pub fn SidebarInput(props: SidebarInputProps) -> Element {
    let merged_class = cn2("cn-sidebar-input", props.class.as_deref());
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-input", None, false),
            Attribute::new("data-sidebar", "input", None, false),
        ],
        props.attributes,
    );

    rsx! {
        Input {
            id: props.id,
            class: merged_class,
            r#type: props.r#type,
            attributes: attributes,
        }
    }
}

/// Properties for [`SidebarHeader`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarHeaderProps {
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Header content.
    #[props(default)]
    pub children: Element,
}

/// Sticky top header section inside a [`Sidebar`].
#[component]
pub fn SidebarHeader(props: SidebarHeaderProps) -> Element {
    let merged_class = cn2("cn-sidebar-header flex flex-col", props.class.as_deref());
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-header", None, false),
            Attribute::new("data-sidebar", "header", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`SidebarFooter`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarFooterProps {
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Footer content.
    #[props(default)]
    pub children: Element,
}

/// Sticky bottom footer section inside a [`Sidebar`].
#[component]
pub fn SidebarFooter(props: SidebarFooterProps) -> Element {
    let merged_class = cn2("cn-sidebar-footer flex flex-col", props.class.as_deref());
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-footer", None, false),
            Attribute::new("data-sidebar", "footer", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`SidebarSeparator`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarSeparatorProps {
    /// Optional explicit element `id`.
    #[props(default, into)]
    pub id: Option<String>,
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Optional inline CSS style string.
    #[props(default, into)]
    pub style: Option<String>,
    /// Separator orientation.
    #[props(default)]
    pub orientation: SeparatorOrientation,
    /// Whether the separator is purely decorative.
    #[props(default = true)]
    pub decorative: bool,
    /// Additional global HTML attributes forwarded onto [`Separator`].
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Horizontal or vertical divider styled for inside a [`Sidebar`].
#[component]
pub fn SidebarSeparator(props: SidebarSeparatorProps) -> Element {
    let merged_class = cn2("cn-sidebar-separator w-auto", props.class.as_deref());
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-separator", None, false),
            Attribute::new("data-sidebar", "separator", None, false),
        ],
        props.attributes,
    );

    rsx! {
        Separator {
            id: props.id,
            class: merged_class,
            style: props.style,
            orientation: props.orientation,
            decorative: props.decorative,
            attributes: attributes,
        }
    }
}

/// Properties for [`SidebarContent`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarContentProps {
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Scrollable sidebar body content.
    #[props(default)]
    pub children: Element,
}

/// Scrollable middle body container inside a [`Sidebar`].
#[component]
pub fn SidebarContent(props: SidebarContentProps) -> Element {
    let merged_class = cn2(
        "cn-sidebar-content flex min-h-0 flex-1 flex-col overflow-auto group-data-[collapsible=icon]:overflow-hidden",
        props.class.as_deref(),
    );
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-content", None, false),
            Attribute::new("data-sidebar", "content", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`SidebarGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarGroupProps {
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Group content.
    #[props(default)]
    pub children: Element,
}

/// Logical section container inside [`SidebarContent`].
#[component]
pub fn SidebarGroup(props: SidebarGroupProps) -> Element {
    let merged_class = cn2(
        "cn-sidebar-group relative flex w-full min-w-0 flex-col",
        props.class.as_deref(),
    );
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-group", None, false),
            Attribute::new("data-sidebar", "group", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`SidebarGroupLabel`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarGroupLabelProps {
    /// Optional polymorphic render callback receiving merged attributes instead of rendering `<div>`.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Label text or elements.
    #[props(default)]
    pub children: Element,
}

/// Section heading inside a [`SidebarGroup`].
#[component]
pub fn SidebarGroupLabel(props: SidebarGroupLabelProps) -> Element {
    let merged_class = cn2(
        "cn-sidebar-group-label flex shrink-0 items-center outline-hidden [&>svg]:shrink-0",
        props.class.as_deref(),
    );
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-group-label", None, false),
            Attribute::new("data-sidebar", "group-label", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    if let Some(render_child) = props.child {
        return render_child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`SidebarGroupAction`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarGroupActionProps {
    /// Optional polymorphic render callback receiving merged attributes instead of rendering `<button>`.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Action icon or content.
    #[props(default)]
    pub children: Element,
}

/// Action button positioned at the trailing edge of a [`SidebarGroup`].
#[component]
pub fn SidebarGroupAction(props: SidebarGroupActionProps) -> Element {
    let merged_class = cn2(
        "cn-sidebar-group-action flex aspect-square items-center justify-center outline-hidden transition-transform group-data-[collapsible=icon]:hidden after:absolute after:-inset-2 md:after:hidden [&>svg]:shrink-0",
        props.class.as_deref(),
    );
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-group-action", None, false),
            Attribute::new("data-sidebar", "group-action", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    if let Some(render_child) = props.child {
        return render_child.call(merged);
    }

    rsx! {
        button {
            r#type: "button",
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`SidebarGroupContent`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarGroupContentProps {
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Group content children.
    #[props(default)]
    pub children: Element,
}

/// Content container inside a [`SidebarGroup`].
#[component]
pub fn SidebarGroupContent(props: SidebarGroupContentProps) -> Element {
    let merged_class = cn2("cn-sidebar-group-content w-full", props.class.as_deref());
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-group-content", None, false),
            Attribute::new("data-sidebar", "group-content", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`SidebarMenu`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarMenuProps {
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto `<ul>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Menu items.
    #[props(default)]
    pub children: Element,
}

/// Unordered navigation menu list inside a [`SidebarGroupContent`].
#[component]
pub fn SidebarMenu(props: SidebarMenuProps) -> Element {
    let merged_class = cn2(
        "cn-sidebar-menu flex w-full min-w-0 flex-col",
        props.class.as_deref(),
    );
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-menu", None, false),
            Attribute::new("data-sidebar", "menu", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        ul {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`SidebarMenuItem`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarMenuItemProps {
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto `<li>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Menu item children.
    #[props(default)]
    pub children: Element,
}

/// Individual list item inside a [`SidebarMenu`].
#[component]
pub fn SidebarMenuItem(props: SidebarMenuItemProps) -> Element {
    let merged_class = cn2("group/menu-item relative", props.class.as_deref());
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-menu-item", None, false),
            Attribute::new("data-sidebar", "menu-item", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        li {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`SidebarMenuButton`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarMenuButtonProps {
    /// Marks the button as the active navigation entry (`data-active="true"`).
    #[props(default = false)]
    pub is_active: bool,
    /// Visual style variant.
    #[props(default)]
    pub variant: SidebarMenuButtonVariant,
    /// Button height/text size variant.
    #[props(default)]
    pub size: SidebarMenuButtonSize,
    /// Optional tooltip label shown when the desktop sidebar is collapsed.
    #[props(default, into)]
    pub tooltip: Option<String>,
    /// Blitz `:has()` fallback: reserves trailing `pe-8` space when paired with [`SidebarMenuAction`].
    #[props(default = false)]
    pub has_action: bool,
    /// Optional polymorphic render callback receiving merged attributes instead of rendering `<button>`.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button label/icon children.
    #[props(default)]
    pub children: Element,
}

/// Primary interactive button inside a [`SidebarMenuItem`].
///
/// Keeps its [`Tooltip`] mounted whenever `tooltip` is provided and toggles
/// `disabled` / `hidden` cleanly across collapsed and expanded states without
/// remounting the button or dropping focus.
#[component]
pub fn SidebarMenuButton(props: SidebarMenuButtonProps) -> Element {
    let ctx = use_sidebar();
    let side_ctx = try_use_context::<SidebarSideContext>();
    let sidebar_side = side_ctx
        .map(|c| *c.side.read())
        .unwrap_or(SidebarSide::Left);
    let dir_override = side_ctx.and_then(|c| *c.dir.read());
    let dir = use_direction(dir_override);
    let tooltip_side = resolve_sidebar_tooltip_side(sidebar_side, dir);
    let variant_classes = sidebar_menu_button_variants(props.variant, props.size, None);
    let merged_class = cn([
        variant_classes.as_str(),
        if props.has_action { "pe-8" } else { "" },
        props.class.as_deref().unwrap_or_default(),
    ]);

    let base = vec![
        Attribute::new("data-slot", "sidebar-menu-button", None, false),
        Attribute::new("data-sidebar", "menu-button", None, false),
        Attribute::new("data-size", props.size.as_str(), None, false),
        Attribute::new(
            "data-active",
            if props.is_active { "true" } else { "false" },
            None,
            false,
        ),
        Attribute::new("class", merged_class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    if let Some(tooltip_text) = props.tooltip {
        let show_tooltip = ctx.state() == SidebarState::Collapsed && !ctx.is_mobile();
        let user_child = props.child;
        let children = props.children;
        return rsx! {
            Tooltip {
                disabled: !show_tooltip,
                TooltipTrigger {
                    child: Callback::new(move |trigger_attrs: Vec<Attribute>| {
                        let combined = merge_props(trigger_attrs, merged.clone());
                        if let Some(render_child) = user_child {
                            render_child.call(combined)
                        } else {
                            rsx! {
                                button {
                                    r#type: "button",
                                    ..combined,
                                    {children.clone()}
                                }
                            }
                        }
                    }),
                }
                TooltipContent {
                    side: tooltip_side,
                    align: TooltipAlign::Center,
                    hidden: !show_tooltip,
                    "{tooltip_text}"
                }
            }
        };
    }

    if let Some(render_child) = props.child {
        return render_child.call(merged);
    }

    rsx! {
        button {
            r#type: "button",
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`SidebarMenuAction`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarMenuActionProps {
    /// Optional polymorphic render callback receiving merged attributes instead of rendering `<button>`.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Reveals the action only on item hover/focus on desktop viewports when `true`.
    #[props(default = false)]
    pub show_on_hover: bool,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Action icon or content.
    #[props(default)]
    pub children: Element,
}

/// Secondary action button positioned beside a [`SidebarMenuButton`].
#[component]
pub fn SidebarMenuAction(props: SidebarMenuActionProps) -> Element {
    let merged_class = cn([
        "cn-sidebar-menu-action flex items-center justify-center outline-hidden transition-transform group-data-[collapsible=icon]:hidden after:absolute after:-inset-2 md:after:hidden [&>svg]:shrink-0",
        if props.show_on_hover {
            "group-focus-within/menu-item:opacity-100 group-hover/menu-item:opacity-100 peer-data-active/menu-button:text-sidebar-accent-foreground aria-expanded:opacity-100 md:opacity-0"
        } else {
            ""
        },
        props.class.as_deref().unwrap_or_default(),
    ]);
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-menu-action", None, false),
            Attribute::new("data-sidebar", "menu-action", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    if let Some(render_child) = props.child {
        return render_child.call(merged);
    }

    rsx! {
        button {
            r#type: "button",
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`SidebarMenuBadge`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarMenuBadgeProps {
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Badge text or counter.
    #[props(default)]
    pub children: Element,
}

/// Trailing counter or status badge inside a [`SidebarMenuItem`].
#[component]
pub fn SidebarMenuBadge(props: SidebarMenuBadgeProps) -> Element {
    let merged_class = cn2(
        "cn-sidebar-menu-badge flex items-center justify-center tabular-nums select-none group-data-[collapsible=icon]:hidden",
        props.class.as_deref(),
    );
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-menu-badge", None, false),
            Attribute::new("data-sidebar", "menu-badge", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`SidebarMenuSkeleton`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarMenuSkeletonProps {
    /// Renders a leading icon placeholder when `true`.
    #[props(default = false)]
    pub show_icon: bool,
    /// Optional explicit CSS width for the text skeleton (e.g. `"65%"`).
    #[props(default, into)]
    pub width: Option<String>,
    /// Optional deterministic index selecting from `["70%", "55%", "85%", "62%", "78%"]`.
    #[props(default)]
    pub seed: Option<usize>,
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Deterministic SSR/SSG-safe loading skeleton for a sidebar menu item.
#[component]
pub fn SidebarMenuSkeleton(props: SidebarMenuSkeletonProps) -> Element {
    let resolved_width = resolve_skeleton_width(props.width.as_deref(), props.seed);
    let merged_class = cn2(
        "cn-sidebar-menu-skeleton flex items-center",
        props.class.as_deref(),
    );
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-menu-skeleton", None, false),
            Attribute::new("data-sidebar", "menu-skeleton", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            if props.show_icon {
                Skeleton {
                    class: "cn-sidebar-menu-skeleton-icon",
                    "data-sidebar": "menu-skeleton-icon",
                }
            }
            Skeleton {
                class: "cn-sidebar-menu-skeleton-text max-w-(--skeleton-width) flex-1",
                style: format!("--skeleton-width: {resolved_width};"),
                "data-sidebar": "menu-skeleton-text",
            }
        }
    }
}

/// Properties for [`SidebarMenuSub`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarMenuSubProps {
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto `<ul>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Nested submenu items.
    #[props(default)]
    pub children: Element,
}

/// Nested submenu list inside a [`SidebarMenuItem`].
#[component]
pub fn SidebarMenuSub(props: SidebarMenuSubProps) -> Element {
    let merged_class = cn2(
        "cn-sidebar-menu-sub flex min-w-0 flex-col",
        props.class.as_deref(),
    );
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-menu-sub", None, false),
            Attribute::new("data-sidebar", "menu-sub", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        ul {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`SidebarMenuSubItem`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarMenuSubItemProps {
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto `<li>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Submenu item children.
    #[props(default)]
    pub children: Element,
}

/// Individual list item inside a [`SidebarMenuSub`].
#[component]
pub fn SidebarMenuSubItem(props: SidebarMenuSubItemProps) -> Element {
    let merged_class = cn2("group/menu-sub-item relative", props.class.as_deref());
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "sidebar-menu-sub-item", None, false),
            Attribute::new("data-sidebar", "menu-sub-item", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        li {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`SidebarMenuSubButton`].
#[derive(Clone, PartialEq, Props)]
pub struct SidebarMenuSubButtonProps {
    /// Text size variant (`sm` or `md`).
    #[props(default)]
    pub size: SidebarMenuSubButtonSize,
    /// Marks the sub-button as active (`data-active="true"`).
    #[props(default = false)]
    pub is_active: bool,
    /// Optional `href` forwarded onto the anchor element (or polymorphic child).
    #[props(default, into)]
    pub href: Option<String>,
    /// Optional polymorphic render callback receiving merged attributes instead of rendering `<a>`.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional CSS classes merged via [`cn2`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded onto the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Link content.
    #[props(default)]
    pub children: Element,
}

/// Navigable link inside a [`SidebarMenuSubItem`].
#[component]
pub fn SidebarMenuSubButton(props: SidebarMenuSubButtonProps) -> Element {
    let merged_class = cn2(
        "cn-sidebar-menu-sub-button flex min-w-0 -translate-x-px items-center overflow-hidden outline-hidden group-data-[collapsible=icon]:hidden disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50 [&>span:last-child]:truncate [&>svg]:shrink-0",
        props.class.as_deref(),
    );
    let mut base = vec![
        Attribute::new("data-slot", "sidebar-menu-sub-button", None, false),
        Attribute::new("data-sidebar", "menu-sub-button", None, false),
        Attribute::new("data-size", props.size.as_str(), None, false),
        Attribute::new(
            "data-active",
            if props.is_active { "true" } else { "false" },
            None,
            false,
        ),
        Attribute::new("class", merged_class, None, false),
    ];
    if let Some(href) = props.href {
        base.push(Attribute::new("href", href, None, false));
    }
    let merged = merge_props(base, props.attributes);

    if let Some(render_child) = props.child {
        return render_child.call(merged);
    }

    rsx! {
        a {
            ..merged,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    #[test]
    fn sidebar_enums_and_constants_match_defaults() {
        assert_eq!(SIDEBAR_COOKIE_NAME, "sidebar_state");
        assert_eq!(SIDEBAR_COOKIE_MAX_AGE, 604_800);
        assert_eq!(SIDEBAR_WIDTH, "16rem");
        assert_eq!(SIDEBAR_WIDTH_MOBILE, "18rem");
        assert_eq!(SIDEBAR_WIDTH_ICON, "3rem");
        assert_eq!(SIDEBAR_KEYBOARD_SHORTCUT, "b");

        assert_eq!(SidebarSide::default(), SidebarSide::Left);
        assert_eq!(SidebarSide::Left.to_sheet_side(), SheetSide::Left);
        assert_eq!(SidebarSide::Right.to_sheet_side(), SheetSide::Right);
        assert_eq!(SidebarVariant::default(), SidebarVariant::Sidebar);
        assert_eq!(SidebarCollapsible::default(), SidebarCollapsible::Offcanvas);
        assert_eq!(
            SidebarMenuButtonVariant::default(),
            SidebarMenuButtonVariant::Default
        );
        assert_eq!(
            SidebarMenuButtonSize::default(),
            SidebarMenuButtonSize::Default
        );
        assert_eq!(
            SidebarMenuSubButtonSize::default(),
            SidebarMenuSubButtonSize::Md
        );
    }

    #[test]
    fn sidebar_menu_button_variants_composes_base_variant_size_and_override() {
        let default_classes = sidebar_menu_button_variants(
            SidebarMenuButtonVariant::default(),
            SidebarMenuButtonSize::default(),
            None,
        );
        let default_tokens: Vec<&str> = default_classes.split_whitespace().collect();
        assert!(default_tokens.contains(&"peer/menu-button"));
        assert!(default_tokens.contains(&"flex"));
        assert!(default_tokens.contains(&"w-full"));
        for token in SidebarMenuButtonVariant::Default
            .cn_class()
            .split_whitespace()
            .chain(SidebarMenuButtonSize::Default.cn_class().split_whitespace())
        {
            assert!(
                default_tokens.contains(&token),
                "missing default token `{token}` in: {default_classes}"
            );
        }

        let custom = sidebar_menu_button_variants(
            SidebarMenuButtonVariant::Outline,
            SidebarMenuButtonSize::Lg,
            Some("tracking-wide"),
        );
        let custom_tokens: Vec<&str> = custom.split_whitespace().collect();
        for token in SidebarMenuButtonVariant::Outline
            .cn_class()
            .split_whitespace()
            .chain(SidebarMenuButtonSize::Lg.cn_class().split_whitespace())
        {
            assert!(
                custom_tokens.contains(&token),
                "missing custom token `{token}` in: {custom}"
            );
        }
        assert!(custom_tokens.contains(&"tracking-wide"));
    }

    #[test]
    fn sidebar_menu_skeleton_width_is_deterministic() {
        assert_eq!(resolve_skeleton_width(None, None), "70%");
        assert_eq!(resolve_skeleton_width(None, Some(0)), "70%");
        assert_eq!(resolve_skeleton_width(None, Some(1)), "55%");
        assert_eq!(resolve_skeleton_width(None, Some(2)), "85%");
        assert_eq!(resolve_skeleton_width(None, Some(3)), "62%");
        assert_eq!(resolve_skeleton_width(None, Some(4)), "78%");
        assert_eq!(resolve_skeleton_width(None, Some(5)), "70%");
        assert_eq!(resolve_skeleton_width(Some("64%"), Some(2)), "64%");
        assert_eq!(resolve_skeleton_width(Some("   "), Some(1)), "55%");
    }

    #[test]
    fn sidebar_provider_toggles_open_and_state_in_virtual_dom() {
        #[component]
        fn Probe(captured: Rc<RefCell<Option<SidebarContext>>>) -> Element {
            let ctx = use_sidebar();
            *captured.borrow_mut() = Some(ctx);
            rsx! {
                div { "data-probe-state": ctx.state().as_str() }
            }
        }

        let captured: Rc<RefCell<Option<SidebarContext>>> = Rc::new(RefCell::new(None));
        let captured_in_dom = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Option<SidebarContext>>>| {
                rsx! {
                    SidebarProvider {
                        default_open: true,
                        Probe { captured }
                    }
                }
            },
            captured_in_dom,
        );
        dom.rebuild_in_place();

        let mut ctx = captured
            .borrow()
            .expect("SidebarContext should be provided");
        dom.in_scope(ScopeId::APP, || {
            assert!(ctx.open());
            assert_eq!(ctx.state(), SidebarState::Expanded);
            assert!(!ctx.is_mobile());

            ctx.toggle_sidebar();
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        dom.in_scope(ScopeId::APP, || {
            assert!(!ctx.open());
            assert_eq!(ctx.state(), SidebarState::Collapsed);

            ctx.toggle_sidebar();
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        dom.in_scope(ScopeId::APP, || {
            assert!(ctx.open());
            assert_eq!(ctx.state(), SidebarState::Expanded);
        });
    }

    #[test]
    fn sidebar_trigger_and_compound_parts_mount_and_toggle_in_virtual_dom() {
        #[component]
        fn CaptureCtx(slot: Rc<RefCell<Option<SidebarContext>>>) -> Element {
            *slot.borrow_mut() = try_use_sidebar();
            rsx! {}
        }

        let ctx_slot: Rc<RefCell<Option<SidebarContext>>> = Rc::new(RefCell::new(None));
        let ctx_slot_in_dom = ctx_slot.clone();

        let mut dom = VirtualDom::new_with_props(
            |slot: Rc<RefCell<Option<SidebarContext>>>| {
                rsx! {
                    SidebarProvider {
                        has_inset: true,
                        CaptureCtx { slot }
                        Sidebar {
                            variant: SidebarVariant::Inset,
                            collapsible: SidebarCollapsible::Icon,
                            SidebarHeader {
                                SidebarInput { placeholder: "Search..." }
                            }
                            SidebarContent {
                                SidebarGroup {
                                    SidebarGroupLabel { "Workspace" }
                                    SidebarGroupAction { "+" }
                                    SidebarGroupContent {
                                        SidebarMenu {
                                            SidebarMenuItem {
                                                SidebarMenuButton {
                                                    is_active: true,
                                                    has_action: true,
                                                    tooltip: "Dashboard",
                                                    "Dashboard"
                                                }
                                                SidebarMenuAction {
                                                    show_on_hover: true,
                                                    "..."
                                                }
                                                SidebarMenuBadge { "3" }
                                                SidebarMenuSub {
                                                    SidebarMenuSubItem {
                                                        SidebarMenuSubButton {
                                                            href: "#overview",
                                                            is_active: true,
                                                            "Overview"
                                                        }
                                                    }
                                                }
                                            }
                                            SidebarMenuItem {
                                                SidebarMenuSkeleton {
                                                    show_icon: true,
                                                    seed: 1,
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            SidebarSeparator {}
                            SidebarFooter { "Footer" }
                            SidebarRail {}
                        }
                        SidebarInset {
                            SidebarTrigger {}
                        }
                    }
                }
            },
            ctx_slot_in_dom,
        );
        dom.rebuild_in_place();

        let mut ctx = ctx_slot
            .borrow()
            .expect("SidebarContext should be available inside SidebarProvider");
        dom.in_scope(ScopeId::APP, || {
            assert_eq!(ctx.state(), SidebarState::Expanded);

            // Toggle into collapsed state to exercise conditional collapsed tooltip branch on SidebarMenuButton.
            ctx.toggle_sidebar();
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        dom.in_scope(ScopeId::APP, || {
            assert_eq!(ctx.state(), SidebarState::Collapsed);
        });
    }

    #[test]
    fn sidebar_uncontrolled_with_on_open_change_updates_internal_state_and_invokes_callback() {
        #[component]
        fn CaptureCtx(slot: Rc<RefCell<Option<SidebarContext>>>) -> Element {
            *slot.borrow_mut() = try_use_sidebar();
            rsx! {}
        }

        let ctx_slot: Rc<RefCell<Option<SidebarContext>>> = Rc::new(RefCell::new(None));
        let callback_log: Rc<RefCell<Vec<bool>>> = Rc::new(RefCell::new(Vec::new()));
        let cb_log_inner = callback_log.clone();

        let mut dom = VirtualDom::new_with_props(
            |(slot, log): (
                Rc<RefCell<Option<SidebarContext>>>,
                Rc<RefCell<Vec<bool>>>,
            )| {
                rsx! {
                    SidebarProvider {
                        default_open: true,
                        on_open_change: move |next: bool| {
                            log.borrow_mut().push(next);
                        },
                        CaptureCtx { slot }
                    }
                }
            },
            (ctx_slot.clone(), cb_log_inner),
        );
        dom.rebuild_in_place();

        let mut ctx = ctx_slot.borrow().expect("SidebarContext available");
        dom.in_scope(ScopeId::APP, || {
            assert!(ctx.open());
            ctx.set_open(false);
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        dom.in_scope(ScopeId::APP, || {
            assert!(
                !ctx.open(),
                "uncontrolled SidebarProvider must update internal_open even when on_open_change is set"
            );
            assert_eq!(ctx.state(), SidebarState::Collapsed);
        });
        assert_eq!(*callback_log.borrow(), vec![false]);
    }

    #[test]
    fn sidebar_tooltip_side_resolves_for_side_and_direction_and_stays_mounted() {
        assert_eq!(
            resolve_sidebar_tooltip_side(SidebarSide::Left, Direction::Ltr),
            TooltipSide::Right
        );
        assert_eq!(
            resolve_sidebar_tooltip_side(SidebarSide::Right, Direction::Ltr),
            TooltipSide::Left
        );
        assert_eq!(
            resolve_sidebar_tooltip_side(SidebarSide::Left, Direction::Rtl),
            TooltipSide::Left
        );
        assert_eq!(
            resolve_sidebar_tooltip_side(SidebarSide::Right, Direction::Rtl),
            TooltipSide::Right
        );

        // Verify SidebarMenuButton mounts Tooltip trigger even while expanded (zero remount on collapse).
        let trigger_attrs: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_attrs = trigger_attrs.clone();
        let mut dom = VirtualDom::new_with_props(
            |out: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    SidebarProvider {
                        default_open: true,
                        Sidebar {
                            side: SidebarSide::Right,
                            SidebarMenuButton {
                                tooltip: "Settings",
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    let mut guard = out.borrow_mut();
                                    guard.clear();
                                    for attr in &attrs {
                                        if let dioxus::core::AttributeValue::Text(v) = &attr.value {
                                            guard.push((attr.name.to_string(), v.clone()));
                                        }
                                    }
                                    rsx! { button { ..attrs, "Settings" } }
                                }),
                            }
                        }
                    }
                }
            },
            captured_attrs,
        );
        dom.rebuild_in_place();

        let attrs = trigger_attrs.borrow();
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "sidebar-menu-button"),
            "SidebarMenuButton with tooltip must preserve data-slot=sidebar-menu-button: {attrs:?}"
        );
        assert!(
            !attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "tooltip-trigger"),
            "TooltipTrigger must not overwrite SidebarMenuButton data-slot: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, _)| k == "data-state"),
            "SidebarMenuButton with tooltip must keep TooltipTrigger mounted while expanded: {attrs:?}"
        );
    }
}
