use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
const THEME_STORAGE_KEY: &str = "shadcn-dioxus-theme";

#[cfg(target_arch = "wasm32")]
const LAYOUT_STORAGE_KEY: &str = "shadcn-dioxus-layout";

/// Visual color scheme mode for the documentation site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    pub const fn toggle(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// Shared context holding the active theme signal.
///
/// Stored as `Option<ThemeMode>` so SSR and initial WASM hydration frame 0 both evaluate
/// identically (`None` -> `ThemeMode::Light`, `is_dark() == false`) before post-hydration
/// `use_effect` resolves the browser's `localStorage` / `prefers-color-scheme` preference.
#[derive(Clone, Copy)]
pub struct ThemeContext(pub Signal<Option<ThemeMode>>);

impl ThemeContext {
    pub fn mode(&self) -> ThemeMode {
        (self.0)().unwrap_or(ThemeMode::Light)
    }

    pub fn is_dark(&self) -> bool {
        self.mode().is_dark()
    }

    pub fn set(&mut self, mode: ThemeMode) {
        self.0.set(Some(mode));
        apply_theme_class_to_dom(mode);
        persist_theme_to_storage(mode);
    }

    pub fn toggle(&mut self) {
        let current = (self.0)().unwrap_or_else(read_initial_theme);
        let next = current.toggle();
        self.set(next);
    }
}

/// Provides light/dark theme state synchronized with `localStorage` and `<html>` `.dark`.
#[component]
pub fn ThemeProvider(children: Element) -> Element {
    #[allow(unused_mut)]
    let mut theme_signal: Signal<Option<ThemeMode>> = use_signal(|| None);

    use_effect(move || {
        #[cfg(target_arch = "wasm32")]
        {
            match theme_signal() {
                None => {
                    let initial = read_initial_theme();
                    theme_signal.set(Some(initial));
                }
                Some(mode) => {
                    apply_theme_class_to_dom(mode);
                }
            }
        }
    });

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
            let mut theme_ctx = ThemeContext(theme_signal);
            let cb = Closure::wrap(Box::new(move |evt: web_sys::KeyboardEvent| {
                let key = evt.key();
                if (key == "d" || key == "D")
                    && !evt.meta_key()
                    && !evt.ctrl_key()
                    && !evt.alt_key()
                    && !is_editable_event_target(&evt)
                {
                    evt.prevent_default();
                    theme_ctx.toggle();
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

    use_context_provider(|| ThemeContext(theme_signal));

    rsx! {
        {children}
    }
}

/// Consumes the active [`ThemeContext`].
pub fn use_theme() -> ThemeContext {
    use_context::<ThemeContext>()
}

/// Container width layout mode for the documentation site (`layout-fixed` vs `layout-full`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutMode {
    Fixed,
    Full,
}

impl LayoutMode {
    pub const fn is_fixed(self) -> bool {
        matches!(self, Self::Fixed)
    }

    pub const fn is_full(self) -> bool {
        matches!(self, Self::Full)
    }

    pub const fn toggle(self) -> Self {
        match self {
            Self::Fixed => Self::Full,
            Self::Full => Self::Fixed,
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fixed => "fixed",
            Self::Full => "full",
        }
    }
}

/// Shared context holding the active layout mode signal.
///
/// Stored as `Option<LayoutMode>` so SSR and initial WASM hydration frame 0 both evaluate
/// identically (`None` -> `LayoutMode::Fixed`) before post-hydration `use_effect` resolves
/// `localStorage["shadcn-dioxus-layout"]`.
#[derive(Clone, Copy)]
pub struct LayoutContext(pub Signal<Option<LayoutMode>>);

impl LayoutContext {
    pub fn mode(&self) -> LayoutMode {
        (self.0)().unwrap_or(LayoutMode::Fixed)
    }

    pub fn is_fixed(&self) -> bool {
        self.mode().is_fixed()
    }

    pub fn is_full(&self) -> bool {
        self.mode().is_full()
    }

    pub fn set(&mut self, mode: LayoutMode) {
        self.0.set(Some(mode));
        apply_layout_class_to_dom(mode);
        persist_layout_to_storage(mode);
    }

    pub fn toggle(&mut self) {
        let current = (self.0)().unwrap_or_else(read_initial_layout);
        let next = current.toggle();
        self.set(next);
    }
}

/// Provides `fixed` / `full` layout state synchronized with `localStorage` and `<html>` `.layout-*`.
#[component]
pub fn LayoutProvider(children: Element) -> Element {
    #[allow(unused_mut)]
    let mut layout_signal: Signal<Option<LayoutMode>> = use_signal(|| None);

    use_effect(move || {
        #[cfg(target_arch = "wasm32")]
        {
            match layout_signal() {
                None => {
                    let initial = read_initial_layout();
                    layout_signal.set(Some(initial));
                }
                Some(mode) => {
                    apply_layout_class_to_dom(mode);
                }
            }
        }
    });

    use_context_provider(|| LayoutContext(layout_signal));

    rsx! {
        {children}
    }
}

/// Consumes the active [`LayoutContext`].
pub fn use_layout() -> LayoutContext {
    use_context::<LayoutContext>()
}

/// Copies `text` to the browser clipboard when running on `wasm32`.
pub fn copy_to_clipboard(text: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            let _ = window.navigator().clipboard().write_text(text);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = text;
    }
}

fn read_initial_theme() -> ThemeMode {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                if let Ok(Some(saved)) = storage.get_item(THEME_STORAGE_KEY) {
                    return match saved.as_str() {
                        "dark" => ThemeMode::Dark,
                        _ => ThemeMode::Light,
                    };
                }
            }
            if let Ok(Some(mql)) = window.match_media("(prefers-color-scheme: dark)") {
                if mql.matches() {
                    return ThemeMode::Dark;
                }
            }
        }
    }
    ThemeMode::Light
}

fn apply_theme_class_to_dom(mode: ThemeMode) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Some(document) = window.document() {
                if let Some(root) = document.document_element() {
                    let class_list = root.class_list();
                    if mode.is_dark() {
                        let _ = class_list.add_1("dark");
                    } else {
                        let _ = class_list.remove_1("dark");
                    }
                }
                if let Ok(Some(meta)) = document.query_selector("meta[name='theme-color']") {
                    let color = if mode.is_dark() { "#09090b" } else { "#ffffff" };
                    let _ = meta.set_attribute("content", color);
                }
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = mode;
    }
}

fn persist_theme_to_storage(mode: ThemeMode) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let _ = storage.set_item(THEME_STORAGE_KEY, mode.as_str());
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = mode;
    }
}

fn read_initial_layout() -> LayoutMode {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                if let Ok(Some(saved)) = storage.get_item(LAYOUT_STORAGE_KEY) {
                    return match saved.as_str() {
                        "full" => LayoutMode::Full,
                        _ => LayoutMode::Fixed,
                    };
                }
            }
        }
    }
    LayoutMode::Fixed
}

fn apply_layout_class_to_dom(mode: LayoutMode) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Some(document) = window.document() {
                if let Some(root) = document.document_element() {
                    let class_list = root.class_list();
                    match mode {
                        LayoutMode::Fixed => {
                            let _ = class_list.remove_1("layout-full");
                            let _ = class_list.add_1("layout-fixed");
                        }
                        LayoutMode::Full => {
                            let _ = class_list.remove_1("layout-fixed");
                            let _ = class_list.add_1("layout-full");
                        }
                    }
                }
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = mode;
    }
}

fn persist_layout_to_storage(mode: LayoutMode) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let _ = storage.set_item(LAYOUT_STORAGE_KEY, mode.as_str());
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = mode;
    }
}

#[cfg(target_arch = "wasm32")]
fn is_editable_element(el: &web_sys::Element) -> bool {
    use wasm_bindgen::JsCast;

    let tag = el.tag_name();
    if matches!(tag.as_str(), "INPUT" | "TEXTAREA" | "SELECT") {
        return true;
    }
    el.dyn_ref::<web_sys::HtmlElement>()
        .is_some_and(|html| html.is_content_editable())
}

#[cfg(target_arch = "wasm32")]
fn is_editable_event_target(evt: &web_sys::KeyboardEvent) -> bool {
    use wasm_bindgen::JsCast;

    if let Some(target) = evt.target() {
        if let Some(el) = target.dyn_ref::<web_sys::Element>() {
            if is_editable_element(el) {
                return true;
            }
        }
    }
    if let Some(window) = web_sys::window() {
        if let Some(document) = window.document() {
            if let Some(el) = document.active_element() {
                return is_editable_element(&el);
            }
        }
    }
    false
}
