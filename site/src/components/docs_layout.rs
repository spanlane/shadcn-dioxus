use std::rc::Rc;
#[cfg(debug_assertions)]
use std::str::FromStr;

use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowLeft, ArrowRight};
use shadcn_dioxus::{ButtonSize, ButtonVariant, SidebarProvider, button_variants};

use crate::components::docs_toc::DocsTableOfContents;
use crate::components::sidebar_nav::DocsSidebar;
use crate::components::site_footer::SiteFooter;
use crate::components::site_header::SiteHeader;
use crate::docs_data::TocEntry;
use crate::routes::Route;

#[cfg(debug_assertions)]
#[component]
fn GuiDiffRouteJumper() -> Element {
    let navigator = use_navigator();
    let mut pending = use_signal(String::new);

    rsx! {
        input {
            r#type: "text",
            "data-gui-route-input": "",
            "aria-label": "GUI diff route jump",
            class: "sr-only",
            value: "{pending}",
            oninput: move |evt| {
                pending.set(evt.value());
            },
            onchange: move |evt| {
                let val = evt.value();
                pending.set(val.clone());
                if let Ok(route) = Route::from_str(val.trim()) {
                    navigator.push(route);
                }
            },
            onkeydown: move |evt| {
                if evt.key() == Key::Named(NamedKey::Enter) {
                    let val = pending.read().clone();
                    if let Ok(route) = Route::from_str(val.trim()) {
                        navigator.push(route);
                    }
                }
            },
        }
    }
}

/// Global application shell (`SiteHeader` + main routed outlet + `SiteFooter`).
#[component]
pub fn AppLayout() -> Element {
    #[cfg(debug_assertions)]
    let route_jumper = rsx! { GuiDiffRouteJumper {} };
    #[cfg(not(debug_assertions))]
    let route_jumper = rsx! {};

    rsx! {
        div {
            "data-slot": "layout",
            class: "group/layout relative z-10 flex min-h-svh flex-col bg-background has-data-[slot=designer]:h-svh has-data-[slot=designer]:overflow-hidden",
            {route_jumper}
            SiteHeader {}
            main {
                class: "flex min-h-0 flex-1 flex-col",
                Outlet::<Route> {}
            }
            SiteFooter {}
        }
    }
}

/// 3-column documentation layout (`SidebarProvider` + `DocsSidebar` + routed docs outlet) nested under `AppLayout`.
#[component]
pub fn DocsLayout() -> Element {
    rsx! {
        div {
            class: "style-nova container-wrapper flex flex-1 flex-col px-2",
            SidebarProvider {
                class: "min-h-min flex-1 items-start px-0 [--top-spacing:0] lg:grid lg:grid-cols-[var(--sidebar-width)_minmax(0,1fr)] lg:[--top-spacing:calc(var(--spacing)*4)] 3xl:fixed:container 3xl:fixed:px-3",
                style: "--sidebar-width: calc(var(--spacing) * 72);",
                DocsSidebar {}
                div {
                    class: "h-full w-full",
                    Outlet::<Route> {}
                }
            }
        }
    }
}

fn scroll_fade_edges(scroll_top: f64, scroll_height: f64, client_height: f64) -> (bool, bool) {
    let has_overflow = scroll_height > client_height + 1.0;
    let fade_top = has_overflow && scroll_top > 1.0;
    let fade_bottom = has_overflow && (scroll_top + client_height < scroll_height - 1.0);
    (fade_top, fade_bottom)
}

fn mounted_scroll_fade_edges(
    scroll_top: f64,
    scroll_size_height: f64,
    client_height: f64,
) -> (bool, bool) {
    // On Blitz Native, `MountedData::get_scroll_size()` reports Taffy's overflow height
    // (`content_height - client_height`), whereas on Web it reports CSSOM `scrollHeight`.
    #[cfg(feature = "native")]
    let scroll_height = client_height + scroll_size_height;
    #[cfg(not(feature = "native"))]
    let scroll_height = scroll_size_height;

    scroll_fade_edges(scroll_top, scroll_height, client_height)
}

fn sync_mounted_scroll_fade(
    mounted: Rc<MountedData>,
    mut fade_top: Signal<bool>,
    mut fade_bottom: Signal<bool>,
) {
    spawn(async move {
        let (Ok(scroll_size), Ok(client_rect), Ok(scroll_offset)) = (
            mounted.get_scroll_size().await,
            mounted.get_client_rect().await,
            mounted.get_scroll_offset().await,
        ) else {
            return;
        };
        let (top, bottom) = mounted_scroll_fade_edges(
            scroll_offset.y,
            scroll_size.height,
            client_rect.height(),
        );
        if *fade_top.peek() != top {
            fade_top.set(top);
        }
        if *fade_bottom.peek() != bottom {
            fade_bottom.set(bottom);
        }
    });
}

/// Page wrapper pairing the bounded center documentation column with the sticky right TOC rail.
#[component]
pub fn DocPageShell(toc: Vec<TocEntry>, children: Element) -> Element {
    let mut toc_container: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut toc_fade_top = use_signal(|| false);
    let mut toc_fade_bottom = use_signal(|| false);
    let toc_key = toc
        .iter()
        .map(|entry| entry.id)
        .collect::<Vec<_>>()
        .join("|");
    let mut tracked_toc_key = use_signal(|| toc_key.clone());
    if *tracked_toc_key.peek() != toc_key {
        tracked_toc_key.set(toc_key);
    }

    use_effect(move || {
        let _key = tracked_toc_key();
        if let Some(data) = toc_container() {
            sync_mounted_scroll_fade(data, toc_fade_top, toc_fade_bottom);
        } else {
            if *toc_fade_top.peek() {
                toc_fade_top.set(false);
            }
            if *toc_fade_bottom.peek() {
                toc_fade_bottom.set(false);
            }
        }
    });

    rsx! {
        div {
            "data-slot": "docs",
            class: "flex scroll-mt-24 items-stretch pb-8 text-[1.05rem] sm:text-[15px] xl:w-full",
            div {
                class: "flex min-w-0 flex-1 flex-col",
                div { class: "h-(--top-spacing) shrink-0" }
                div {
                    class: "mx-auto flex w-full max-w-160 min-w-0 flex-1 flex-col gap-6 px-4 py-6 text-foreground md:px-0 lg:py-8 dark:text-foreground",
                    {children}
                }
            }
            div {
                class: "sticky top-[calc(var(--header-height)+1px)] z-30 ml-auto hidden h-[90svh] w-(--sidebar-width) flex-col gap-4 overflow-hidden overscroll-none pb-8 xl:flex",
                div { class: "h-(--top-spacing) shrink-0" }
                if !toc.is_empty() {
                    div {
                        "data-scroll-fade-top": toc_fade_top().then_some("true"),
                        "data-scroll-fade-bottom": toc_fade_bottom().then_some("true"),
                        class: "scroll-fade no-scrollbar flex flex-col gap-8 overflow-y-auto px-8",
                        onmounted: move |evt: MountedEvent| {
                            let data = evt.data();
                            toc_container.set(Some(data.clone()));
                            sync_mounted_scroll_fade(data, toc_fade_top, toc_fade_bottom);
                        },
                        onresize: move |_| {
                            if let Some(data) = toc_container.peek().clone() {
                                sync_mounted_scroll_fade(data, toc_fade_top, toc_fade_bottom);
                            }
                        },
                        onscroll: move |evt: ScrollEvent| {
                            let (top, bottom) = scroll_fade_edges(
                                evt.scroll_top(),
                                evt.scroll_height() as f64,
                                evt.client_height() as f64,
                            );
                            if *toc_fade_top.peek() != top {
                                toc_fade_top.set(top);
                            }
                            if *toc_fade_bottom.peek() != bottom {
                                toc_fade_bottom.set(bottom);
                            }
                        },
                        DocsTableOfContents { items: toc }
                    }
                }
            }
        }
    }
}

/// Compact Previous / Next navigation buttons rendered at the bottom of each documentation page.
///
/// `prev` and `next` tuples carry `(title, path)`.
#[component]
pub fn DocsPager(
    prev: Option<(&'static str, &'static str)>,
    next: Option<(&'static str, &'static str)>,
) -> Element {
    if prev.is_none() && next.is_none() {
        return rsx! {};
    }

    let prev_class = button_variants(
        ButtonVariant::Secondary,
        ButtonSize::Sm,
        Some("h-8 gap-1.5 rounded-md border-0 px-3 text-sm shadow-none has-[>svg]:px-2.5 [&_svg]:size-4"),
    );
    let next_class = button_variants(
        ButtonVariant::Secondary,
        ButtonSize::Sm,
        Some("ml-auto h-8 gap-1.5 rounded-md border-0 px-3 text-sm shadow-none has-[>svg]:px-2.5 [&_svg]:size-4"),
    );

    rsx! {
        div {
            class: "hidden h-16 w-full items-center gap-2 px-4 sm:flex sm:px-0",
            if let Some((prev_title, prev_path)) = prev {
                Link {
                    to: prev_path,
                    "data-slot": "button",
                    class: "{prev_class}",
                    ArrowLeft { class: "size-4", "aria-hidden": "true" }
                    "{prev_title}"
                }
            }
            if let Some((next_title, next_path)) = next {
                Link {
                    to: next_path,
                    "data-slot": "button",
                    class: "{next_class}",
                    "{next_title}"
                    ArrowRight { class: "size-4", "aria-hidden": "true" }
                }
            }
        }
    }
}
