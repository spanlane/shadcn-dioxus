use dioxus::prelude::*;
#[cfg(feature = "demo-examples")]
use shadcn_dioxus_registry::blocks::{
    dashboard_01::Dashboard01,
    login_01::Login01,
    login_02::Login02,
    login_03::Login03,
    login_04::Login04,
    login_05::Login05,
    sidebar_01::Sidebar01,
    sidebar_02::Sidebar02,
    sidebar_03::Sidebar03,
    sidebar_04::Sidebar04,
    sidebar_05::Sidebar05,
    sidebar_06::Sidebar06,
    sidebar_07::Sidebar07,
    signup_01::Signup01,
    signup_02::Signup02,
    signup_03::Signup03,
    signup_04::Signup04,
    signup_05::Signup05,
};
use shadcn_dioxus_schema::STYLES;

use crate::components::PageHead;
use crate::demos::{demo_source, render_demo};
use crate::design_system::ExtraStyleSheet;
use crate::routes::Route;

fn validate_style(style: &str) -> &str {
    if STYLES.contains(&style) {
        style
    } else {
        "nova"
    }
}

#[cfg(feature = "demo-examples")]
pub(crate) fn render_block(name: &str) -> Option<Element> {
    match name {
        "dashboard-01" => Some(rsx! { Dashboard01 {} }),
        "login-01" => Some(rsx! { Login01 {} }),
        "login-02" => Some(rsx! { Login02 {} }),
        "login-03" => Some(rsx! { Login03 {} }),
        "login-04" => Some(rsx! { Login04 {} }),
        "login-05" => Some(rsx! { Login05 {} }),
        "signup-01" => Some(rsx! { Signup01 {} }),
        "signup-02" => Some(rsx! { Signup02 {} }),
        "signup-03" => Some(rsx! { Signup03 {} }),
        "signup-04" => Some(rsx! { Signup04 {} }),
        "signup-05" => Some(rsx! { Signup05 {} }),
        "sidebar-01" => Some(rsx! { Sidebar01 {} }),
        "sidebar-02" => Some(rsx! { Sidebar02 {} }),
        "sidebar-03" => Some(rsx! { Sidebar03 {} }),
        "sidebar-04" => Some(rsx! { Sidebar04 {} }),
        "sidebar-05" => Some(rsx! { Sidebar05 {} }),
        "sidebar-06" => Some(rsx! { Sidebar06 {} }),
        "sidebar-07" => Some(rsx! { Sidebar07 {} }),
        _ => None,
    }
}

#[cfg(not(feature = "demo-examples"))]
pub(crate) fn render_block(_name: &str) -> Option<Element> {
    None
}

#[cfg(target_arch = "wasm32")]
fn apply_document_style_class(style_name: &str) {
    if let Some(window) = web_sys::window() {
        if let Some(doc) = window.document() {
            if let Some(root) = doc.document_element() {
                let list = root.class_list();
                for candidate in STYLES {
                    let _ = list.remove_1(&format!("style-{candidate}"));
                }
                let _ = list.add_1(&format!("style-{style_name}"));
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn apply_document_style_class(_style_name: &str) {}

/// Chromeless full-bleed block and demo preview route at `/view/:style/:name`.
///
/// Temporarily applies the validated `style-{style}` class on `document.documentElement`
/// (so both CSS cascade and portal overlays resolve the requested style) without mutating
/// the user's persisted `localStorage` preset, restoring the active design-system style on unmount.
#[component]
pub fn View(style: String, name: String) -> Element {
    let validated_style = validate_style(&style);
    let validated_style_for_effect = validated_style.to_string();
    let ds = crate::design_system::use_design_system();
    let wrapper_class =
        format!("style-{validated_style} min-h-screen w-full bg-background text-foreground");

    use_effect(move || {
        // Subscribe to design system preset changes so route style wins over DesignSystemProvider.
        let _ = ds.preset.read();
        apply_document_style_class(&validated_style_for_effect);
    });

    use_drop(move || {
        let saved_style = ds.current().style;
        apply_document_style_class(&saved_style);
    });

    let content = if let Some(block_el) = render_block(&name) {
        block_el
    } else if demo_source(&name).is_some() {
        rsx! {
            div {
                class: "flex min-h-screen w-full items-center justify-center p-6",
                {render_demo(&name)}
            }
        }
    } else {
        rsx! {
            div {
                class: "flex min-h-screen w-full flex-col items-center justify-center gap-4 p-6 text-center",
                p {
                    class: "font-mono text-xs font-medium tracking-wider text-muted-foreground uppercase",
                    "View Not Found"
                }
                h1 {
                    class: "text-2xl font-semibold tracking-tight text-foreground",
                    "No block or demo matches `{name}`"
                }
                p {
                    class: "max-w-md text-sm text-muted-foreground",
                    "Check the block or demo identifier, or browse the available building blocks."
                }
                Link {
                    to: Route::BlocksIndex {},
                    class: "inline-flex h-9 items-center rounded-md bg-primary px-4 text-sm font-medium text-primary-foreground transition-opacity hover:opacity-90",
                    "Browse Blocks"
                }
            }
        }
    };

    rsx! {
        PageHead {
            title: format!("{name} ({validated_style}) — View — shadcn-dioxus"),
            description: format!("Live {validated_style} style preview of {name} in shadcn-dioxus."),
            canonical_path: Some(format!("/view/{validated_style}/{name}")),
            robots: Some("noindex, follow".to_string()),
        }
        ExtraStyleSheet { style: validated_style.to_string() }
        div {
            class: "{wrapper_class}",
            "data-view-style": "{validated_style}",
            "data-view-name": "{name}",
            {content}
        }
    }
}
