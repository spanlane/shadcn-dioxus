#![forbid(unsafe_code)]

use dioxus::prelude::*;
use monoxus::tooltip::TooltipProvider;
use shadcn_dioxus::{ToastPosition, ToastToaster, Toaster};

use shadcn_dioxus_site::design_system::DesignSystemProvider;
use shadcn_dioxus_site::routes::Route;
use shadcn_dioxus_site::theme::{LayoutProvider, ThemeProvider};

#[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
#[component]
fn NativeHostedApp() -> Element {
    oxidase::launch::ensure_document_context();

    let window = dioxus_native::use_window();
    use_hook(|| {
        let w = window.clone();
        std::rc::Rc::new(oxidase::launch::bind_host_redraw_requester(move || {
            w.request_redraw();
        }))
    });

    dioxus_native::use_window_event(move |event, _target| match event {
        dioxus_native::winit::event::WindowEvent::RedrawRequested => {
            oxidase::launch::step_hosted_frame();
        }
        dioxus_native::winit::event::WindowEvent::Occluded(occluded) => {
            oxidase::dom::document().set_document_hidden(*occluded);
        }
        dioxus_native::winit::event::WindowEvent::Focused(true) => {
            oxidase::dom::document().dispatch_window_focus();
        }
        dioxus_native::winit::event::WindowEvent::Focused(false) => {
            oxidase::dom::document().dispatch_window_blur();
        }
        dioxus_native::winit::event::WindowEvent::SurfaceResized(_) => {
            oxidase::dom::document().dispatch_window_resize();
        }
        _ => {}
    });

    rsx! {
        style { {include_str!("../assets/tailwind.css")} }
        oxidase::launch::HostedRootWrapper {
            blitz_host::BlitzHost {
                App {}
            }
        }
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
#[component]
fn NativeStyleShell(children: Element) -> Element {
    let theme = shadcn_dioxus_site::theme::use_theme();
    let layout = shadcn_dioxus_site::theme::use_layout();

    let dark_class = if theme.is_dark() { "dark " } else { "" };
    let layout_class = if layout.is_fixed() {
        "layout-fixed"
    } else {
        "layout-full"
    };
    let root_class = format!(
        "{dark_class}{layout_class} [--header-height:calc(var(--spacing)*14)] lg:[--header-height:calc(var(--spacing)*16)] bg-background text-foreground font-sans antialiased min-h-screen"
    );

    rsx! {
        style { {shadcn_dioxus_site::design_system::style_css_str("nova")} }
        style { {shadcn_dioxus_site::design_system::style_css_str("luma")} }
        style { {shadcn_dioxus_site::design_system::style_css_str("rhea")} }
        div {
            class: "{root_class}",
            {children}
        }
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
fn main() {
    blitz_host::init_if_debug("shadcn-dioxus-site", env!("CARGO_PKG_VERSION"));
    let mut window_attributes = dioxus_native::WindowAttributes::default()
        .with_title("shadcn-dioxus Site (Blitz Native)")
        .with_surface_size(dioxus_native::winit::dpi::LogicalSize::new(1440.0, 900.0));
    let hidden = std::env::var("BLITZ_HOST_HIDDEN").as_deref() == Ok("1")
        || std::env::var("BLITZ_HEADLESS").as_deref() == Ok("1");
    if hidden {
        window_attributes = window_attributes.with_visible(false).with_active(false);
    } else if std::env::var("BLITZ_HOST_NO_ACTIVATE").as_deref() == Ok("1") {
        window_attributes = window_attributes.with_active(false);
    }
    let config = dioxus_native::Config::default().with_window_attributes(window_attributes);
    dioxus_native::launch_cfg(NativeHostedApp, vec![], vec![Box::new(config)]);
}

#[cfg(not(any(feature = "server", feature = "native")))]
fn main() {
    dioxus::launch(App);
}

#[cfg(feature = "server")]
fn main() {
    dioxus::server::serve(|| async move {
        use std::sync::Arc;

        use dioxus::server::{
            DioxusRouterExt, IncrementalRendererConfig, ServeConfig,
            axum::{
                Router,
                extract::Request,
                middleware::{self, Next},
                response::Response,
            },
        };

        let config = if std::env::var_os("SHADCN_NO_SSG_CACHE").is_some() {
            ServeConfig::builder()
        } else {
            ServeConfig::builder().incremental(
                IncrementalRendererConfig::new()
                    .static_dir(static_dir())
                    .clear_cache(true),
            )
        };

        // Serialize SSR route renders (1 permit) to avoid a dioxus-core 0.8.0-alpha.4
        // thread-local Runtime race when SsrRendererPool multiplexes multiple VirtualDoms
        // on the same LocalSet thread during concurrent `dx build --ssg` pre-rendering.
        let gate = Arc::new(tokio::sync::Semaphore::new(1));
        let router = Router::new()
            .serve_dioxus_application(config, App)
            .layer(middleware::from_fn(move |req: Request, next: Next| {
                let gate = gate.clone();
                async move {
                    let _permit = gate.acquire_owned().await.expect("ssr gate open");
                    let res: Response = next.run(req).await;
                    res
                }
            }));

        Ok(router)
    });
}

#[cfg(feature = "server")]
fn static_dir() -> std::path::PathBuf {
    std::env::current_exe()
        .expect("current_exe")
        .parent()
        .expect("current_exe parent")
        .join("public")
}

#[server(endpoint = "static_routes")]
async fn static_routes() -> ServerFnResult<Vec<String>> {
    Ok(shadcn_dioxus_site::docs_data::all_static_routes())
}

#[cfg(any(feature = "lens-native", feature = "lens-web"))]
fn build_lens_config() -> lensoxus::LensHostConfig {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let hub_url = std::env::var("LENS_HUB_URL")
            .ok()
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty());
        let hub_token = std::env::var("LENS_HUB_TOKEN")
            .ok()
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty());
        let enable_hub_sync = hub_url.is_some();
        lensoxus::LensHostConfig {
            surface_id: "shadcn-dioxus-site-native".to_owned(),
            hub_url,
            hub_token,
            enable_hub_sync,
            ..lensoxus::LensHostConfig::default()
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let (hub_url, hub_token) = web_sys::window()
            .and_then(|w| w.location().search().ok())
            .and_then(|s| web_sys::UrlSearchParams::new_with_str(&s).ok())
            .map(|params| {
                let url = params
                    .get("hub_url")
                    .map(|v| v.trim().to_owned())
                    .filter(|v| !v.is_empty());
                let token = params
                    .get("hub_token")
                    .map(|v| v.trim().to_owned())
                    .filter(|v| !v.is_empty());
                (url, token)
            })
            .unwrap_or((None, None));
        let enable_hub_sync = hub_url.is_some();
        lensoxus::LensHostConfig {
            surface_id: "shadcn-dioxus-site-web".to_owned(),
            hub_url,
            hub_token,
            enable_hub_sync,
            ..lensoxus::LensHostConfig::default()
        }
    }
}

#[component]
fn App() -> Element {
    #[allow(unused_mut)]
    let mut active_theme_sig: Signal<Option<String>> = use_signal(|| None);
    use_context_provider(|| {
        shadcn_dioxus_site::components::active_theme::ActiveThemeContext(active_theme_sig)
    });

    #[cfg(target_arch = "wasm32")]
    {
        use std::cell::Cell;
        use std::rc::Rc;

        let hydrated = use_hook(|| Rc::new(Cell::new(false)));
        use_effect(move || {
            if hydrated.replace(true) {
                return;
            }
            if let Some(window) = web_sys::window() {
                if let Ok(Some(storage)) = window.local_storage() {
                    if let Ok(Some(saved)) = storage.get_item(
                        shadcn_dioxus_site::components::active_theme::ACTIVE_THEME_STORAGE_KEY,
                    ) {
                        if !saved.is_empty() && saved != "neutral" {
                            active_theme_sig.set(Some(saved));
                        }
                    }
                }
            }
        });
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
    let routed_content = rsx! {
        NativeStyleShell {
            monoxus::MonoxusConfig {
                default_portal_to: Some(monoxus::foundation::overlay::PortalHost::named("site-chrome-portal")),
                Router::<Route> {}
                div {
                    class: "style-nova",
                    Toaster { position: ToastPosition::TopCenter }
                    ToastToaster {}
                }
            }
            div {
                id: "site-chrome-portal",
                class: "style-nova",
            }
        }
    };

    #[cfg(not(all(not(target_arch = "wasm32"), feature = "native")))]
    let routed_content = rsx! {
        monoxus::MonoxusConfig {
            default_portal_to: Some(monoxus::foundation::overlay::PortalHost::named("site-chrome-portal")),
            Router::<Route> {}
            div {
                class: "style-nova",
                Toaster { position: ToastPosition::TopCenter }
                ToastToaster {}
            }
        }
        div {
            id: "site-chrome-portal",
            class: "style-nova",
        }
    };

    const GEIST_FONT: Asset = asset!("/assets/fonts/geist-latin-wght-normal.woff2");
    const GEIST_MONO_FONT: Asset = asset!("/assets/fonts/geist-mono-latin-wght-normal.woff2");

    let app_tree = rsx! {
        TooltipProvider {
            delay_duration: 250,
            skip_delay_duration: 150,
            ThemeProvider {
                LayoutProvider {
                    DesignSystemProvider {
                        {routed_content}
                    }
                }
            }
        }
    };

    #[cfg(any(feature = "lens-native", feature = "lens-web"))]
    let app_tree = {
        let lens_config = use_hook(build_lens_config);
        rsx! {
            lensoxus::LensHost {
                config: lens_config,
                {app_tree}
            }
        }
    };

    rsx! {
        if cfg!(not(feature = "native")) {
            document::Link {
                rel: "icon",
                href: asset!("/assets/favicon.svg"),
            }
            document::Link {
                rel: "preload",
                r#as: "font",
                r#type: "font/woff2",
                crossorigin: "anonymous",
                href: GEIST_FONT,
            }
            document::Link {
                rel: "preload",
                r#as: "font",
                r#type: "font/woff2",
                crossorigin: "anonymous",
                href: GEIST_MONO_FONT,
            }
            document::Style {
                {format!(
                    "@font-face{{font-family:\"Geist\";font-style:normal;font-weight:100 900;font-display:swap;src:url(\"{GEIST_FONT}\") format(\"woff2\");unicode-range:U+0000-00FF,U+0131,U+0152-0153,U+02BB-02BC,U+02C6,U+02DA,U+02DC,U+0304,U+0308,U+0329,U+2000-206F,U+20AC,U+2122,U+2191,U+2193,U+2212,U+2215,U+FEFF,U+FFFD;}}\
@font-face{{font-family:\"Geist Mono\";font-style:normal;font-weight:100 900;font-display:swap;src:url(\"{GEIST_MONO_FONT}\") format(\"woff2\");unicode-range:U+0000-00FF,U+0131,U+0152-0153,U+02BB-02BC,U+02C6,U+02DA,U+02DC,U+0304,U+0308,U+0329,U+2000-206F,U+20AC,U+2122,U+2191,U+2193,U+2212,U+2215,U+FEFF,U+FFFD;}}"
                )}
            }
            document::Stylesheet {
                href: asset!("/assets/tailwind.css"),
            }
        }
        {app_tree}
    }
}
