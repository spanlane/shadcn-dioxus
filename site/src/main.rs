#![forbid(unsafe_code)]

use dioxus::prelude::*;
use monoxus::tooltip::TooltipProvider;

use shadcn_dioxus_site::design_system::DesignSystemProvider;
use shadcn_dioxus_site::routes::Route;
use shadcn_dioxus_site::theme::{LayoutProvider, ThemeProvider};

#[cfg(not(feature = "server"))]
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

    rsx! {
        document::Link {
            rel: "icon",
            href: asset!("/assets/favicon.svg"),
        }
        document::Stylesheet {
            href: asset!("/assets/tailwind.css"),
        }
        TooltipProvider {
            delay_duration: 250,
            skip_delay_duration: 150,
            ThemeProvider {
                LayoutProvider {
                    DesignSystemProvider {
                        Router::<Route> {}
                    }
                }
            }
        }
    }
}
