use dioxus::prelude::*;
use shadcn_dioxus::{
    Sidebar, SidebarCollapsible, SidebarContent, SidebarGroup, SidebarGroupContent,
    SidebarGroupLabel, SidebarMenu, SidebarMenuButtonSize, SidebarMenuButtonVariant,
    SidebarMenuItem, sidebar_menu_button_variants,
};

use crate::docs_data::{NavSection, PAGES_NEW, nav_sections};
use crate::routes::Route;

const TOP_LEVEL_SECTIONS: &[(&str, &str)] = &[
    ("Introduction", "/docs/introduction"),
    ("Components", "/docs/components"),
    ("Installation", "/docs/installation"),
    ("Theming", "/docs/theming"),
    ("CLI", "/docs/cli"),
    ("Forms", "/docs/forms"),
    ("Registry", "/docs/registry"),
    ("Changelog", "/docs/changelog"),
];

const EXCLUDED_SECTIONS: &[&str] = &["Installation", "Dark Mode", "Changelog"];
const EXCLUDED_PAGES: &[&str] = &["/docs", "/docs/introduction", "/docs/changelog"];

fn docs_sidebar_section_rank(title: &str) -> u8 {
    match title {
        "Components" => 0,
        "Get Started" => 1,
        "Registry" => 2,
        _ => 3,
    }
}

fn docs_sidebar_sections(sections: &[NavSection]) -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    let mut visible: Vec<&NavSection> = sections
        .iter()
        .filter(|section| !EXCLUDED_SECTIONS.contains(&section.title))
        .collect();
    visible.sort_by_key(|section| docs_sidebar_section_rank(section.title));

    visible
        .into_iter()
        .map(|section| {
            let mut items: Vec<(&'static str, &'static str)> = section
                .items
                .iter()
                .filter(|item| {
                    let path = item.path.trim_end_matches('/');
                    !EXCLUDED_PAGES.contains(&path)
                        && !(section.title == "Get Started" && path == "/docs/forms")
                })
                .map(|item| (item.title, item.path))
                .collect();

            if section.title == "Get Started" {
                if !items.iter().any(|(_, path)| path.trim_end_matches('/') == "/docs/installation") {
                    items.insert(0, ("Installation", "/docs/installation"));
                }
                if !items.iter().any(|(_, path)| path.trim_end_matches('/') == "/docs/dark-mode") {
                    if let Some(theming_idx) = items
                        .iter()
                        .position(|(_, path)| path.trim_end_matches('/') == "/docs/theming")
                    {
                        items.insert(theming_idx + 1, ("Dark Mode", "/docs/dark-mode"));
                    } else {
                        items.push(("Dark Mode", "/docs/dark-mode"));
                    }
                }
            }

            (section.title, items)
        })
        .collect()
}

#[cfg(target_arch = "wasm32")]
const DOCS_SIDEBAR_SCROLL_KEY: &str = "docs-sidebar-scroll";

#[cfg(target_arch = "wasm32")]
struct SidebarScrollListener {
    container: web_sys::Element,
    callback: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::Event)>,
}

#[cfg(target_arch = "wasm32")]
fn read_scroll_state() -> Option<(String, f64)> {
    let storage = web_sys::window()?.session_storage().ok()??;
    let raw = storage.get_item(DOCS_SIDEBAR_SCROLL_KEY).ok()??;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let pathname = val.get("pathname")?.as_str()?.to_string();
    let scroll_top = val.get("scrollTop")?.as_f64()?;
    Some((pathname, scroll_top))
}

#[cfg(target_arch = "wasm32")]
fn save_scroll_state(container: &web_sys::Element) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(Some(storage)) = window.session_storage() else {
        return;
    };
    let pathname = window.location().pathname().unwrap_or_default();
    let payload = serde_json::json!({
        "pathname": pathname,
        "scrollTop": container.scroll_top(),
    });
    let _ = storage.set_item(DOCS_SIDEBAR_SCROLL_KEY, &payload.to_string());
}

#[cfg(target_arch = "wasm32")]
fn get_active_item(container: &web_sys::Element) -> Option<web_sys::Element> {
    use wasm_bindgen::JsCast;

    let items = container
        .query_selector_all("[data-active=\"true\"]")
        .ok()?;
    let container_rect = container.get_bounding_client_rect();
    let container_center = container_rect.top() + (container.client_height() as f64) / 2.0;

    let mut active: Option<web_sys::Element> = None;
    let mut active_path_len: isize = -1;
    let mut active_distance = f64::INFINITY;

    for idx in 0..items.length() {
        let Some(node) = items.item(idx) else {
            continue;
        };
        let Ok(el) = node.dyn_into::<web_sys::Element>() else {
            continue;
        };
        let href = el.get_attribute("href").or_else(|| {
            el.query_selector("a[href]")
                .ok()
                .flatten()
                .and_then(|a| a.get_attribute("href"))
        });
        let path_len = href.as_ref().map_or(0, |h| h.len() as isize);
        let item_rect = el.get_bounding_client_rect();
        let distance = ((item_rect.top() + item_rect.height() / 2.0) - container_center).abs();

        if path_len > active_path_len
            || (path_len == active_path_len && distance < active_distance)
        {
            active = Some(el);
            active_path_len = path_len;
            active_distance = distance;
        }
    }

    active
}

/// Sticky left documentation sidebar built on the registry `Sidebar` family.
#[component]
pub fn DocsSidebar() -> Element {
    let current_route = use_route::<Route>().to_string();
    let current_path = current_route
        .split(['?', '#'])
        .next()
        .unwrap_or(&current_route)
        .trim_end_matches('/')
        .to_string();

    #[cfg(target_arch = "wasm32")]
    {
        let mut tracked_path = use_signal(|| current_path.clone());
        if *tracked_path.peek() != current_path {
            tracked_path.set(current_path.clone());
        }

        let mut alive = use_hook(|| CopyValue::new(true));
        let mut listener_slot: CopyValue<Option<SidebarScrollListener>> =
            use_hook(|| CopyValue::new(None));

        use_effect(move || {
            let pathname = tracked_path();
            let Some(document) = web_sys::window().and_then(|w| w.document()) else {
                return;
            };
            let Ok(Some(container)) = document.query_selector("[data-docs-sidebar-content]") else {
                return;
            };

            let scroll_state = read_scroll_state();
            if let Some((saved_path, scroll_top)) = scroll_state
                && saved_path.trim_end_matches('/') == pathname
            {
                container.set_scroll_top(scroll_top.round() as i32);
            } else if let Some(active) = get_active_item(&container) {
                let container_rect = container.get_bounding_client_rect();
                let active_rect = active.get_bounding_client_rect();
                if active_rect.top() < container_rect.top()
                    || active_rect.bottom() > container_rect.bottom()
                {
                    let delta = active_rect.top()
                        - container_rect.top()
                        - ((container.client_height() as f64) - active_rect.height()) / 2.0;
                    container.set_scroll_top(container.scroll_top() + delta.round() as i32);
                }
            }

            save_scroll_state(&container);
        });

        use_effect(move || {
            use wasm_bindgen::{JsCast, closure::Closure};

            if !listener_slot.try_read().is_ok_and(|slot| slot.is_none()) {
                return;
            }
            let Some(document) = web_sys::window().and_then(|w| w.document()) else {
                return;
            };
            let Ok(Some(container)) = document.query_selector("[data-docs-sidebar-content]") else {
                return;
            };

            let container_for_cb = container.clone();
            let cb = Closure::<dyn FnMut(web_sys::Event)>::new(move |_evt: web_sys::Event| {
                if !alive.try_read().is_ok_and(|a| *a) {
                    return;
                }
                save_scroll_state(&container_for_cb);
            });

            let opts = web_sys::AddEventListenerOptions::new();
            opts.set_passive(true);
            if container
                .add_event_listener_with_callback_and_add_event_listener_options(
                    "scroll",
                    cb.as_ref().unchecked_ref(),
                    &opts,
                )
                .is_ok()
                && let Ok(mut slot) = listener_slot.try_write()
            {
                *slot = Some(SidebarScrollListener {
                    container,
                    callback: cb,
                });
            }
        });

        use_drop(move || {
            use wasm_bindgen::JsCast;

            if let Ok(mut flag) = alive.try_write() {
                *flag = false;
            }
            if let Ok(mut slot) = listener_slot.try_write()
                && let Some(listener) = slot.take()
            {
                let _ = listener.container.remove_event_listener_with_callback(
                    "scroll",
                    listener.callback.as_ref().unchecked_ref(),
                );
            }
        });
    }

    let menu_btn_class = sidebar_menu_button_variants(
        SidebarMenuButtonVariant::Default,
        SidebarMenuButtonSize::Default,
        Some("relative h-[30px] w-fit overflow-visible border border-transparent text-[0.8rem] font-medium after:absolute after:inset-x-0 after:-inset-y-1 after:z-0 after:rounded-md data-[active=true]:border-accent data-[active=true]:bg-accent 3xl:fixed:w-full 3xl:fixed:max-w-48"),
    );

    let sections = docs_sidebar_sections(nav_sections());

    rsx! {
        Sidebar {
            collapsible: SidebarCollapsible::None,
            class: "sticky top-[calc(var(--header-height)+0.6rem)] z-30 hidden h-[calc(100svh-10rem)] overflow-hidden overscroll-none bg-transparent [--sidebar-menu-width:--spacing(56)] lg:flex",
            div {
                class: "absolute top-12 right-2 bottom-0 hidden h-full w-px bg-[linear-gradient(to_bottom,transparent_0%,var(--border)_10%,var(--border)_90%,transparent_100%)] lg:flex",
            }
            SidebarContent {
                "data-docs-sidebar-content": "",
                class: "w-(--sidebar-menu-width) scroll-fade no-scrollbar overflow-x-hidden pl-2.5",
                SidebarGroup {
                    class: "pt-12",
                    SidebarGroupLabel {
                        class: "font-medium text-muted-foreground",
                        "Sections"
                    }
                    SidebarGroupContent {
                        SidebarMenu {
                            for (label, path) in TOP_LEVEL_SECTIONS.iter().copied() {
                                {
                                    let is_active = current_path == path
                                        || current_path
                                            .strip_prefix(path)
                                            .is_some_and(|rest| rest.starts_with('/'));
                                    let is_new = PAGES_NEW.contains(&path);
                                    rsx! {
                                        SidebarMenuItem {
                                            key: "{path}",
                                            Link {
                                                to: path,
                                                class: "{menu_btn_class}",
                                                "data-slot": "sidebar-menu-button",
                                                "data-sidebar": "menu-button",
                                                "data-active": if is_active { "true" } else { "false" },
                                                "aria-current": is_active.then_some("page"),
                                                span {
                                                    class: "absolute inset-0 flex w-(--sidebar-menu-width) bg-transparent",
                                                }
                                                "{label}"
                                                if is_new {
                                                    span {
                                                        class: "flex size-2 rounded-full bg-blue-500",
                                                        title: "New",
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
                for (section_title, items) in sections.iter() {
                    SidebarGroup {
                        key: "{section_title}",
                        SidebarGroupLabel {
                            class: "font-medium text-muted-foreground",
                            "{section_title}"
                        }
                        SidebarGroupContent {
                            SidebarMenu {
                                class: "gap-0.5",
                                for (item_title, item_path) in items.iter().copied() {
                                    {
                                        let normalized_path = item_path.trim_end_matches('/');
                                        let is_active = current_path == normalized_path
                                            || (matches!(
                                                normalized_path,
                                                "/docs/installation" | "/docs/dark-mode"
                                            ) && current_path
                                                .strip_prefix(normalized_path)
                                                .is_some_and(|rest| rest.starts_with('/')));
                                        let is_new = PAGES_NEW.contains(&item_path);
                                        rsx! {
                                            SidebarMenuItem {
                                                key: "{item_path}",
                                                Link {
                                                    to: item_path,
                                                    class: "{menu_btn_class}",
                                                    "data-slot": "sidebar-menu-button",
                                                    "data-sidebar": "menu-button",
                                                    "data-active": if is_active { "true" } else { "false" },
                                                    "aria-current": is_active.then_some("page"),
                                                    span {
                                                        class: "absolute inset-0 flex w-(--sidebar-menu-width) bg-transparent",
                                                    }
                                                    "{item_title}"
                                                    if is_new {
                                                        span {
                                                            class: "flex size-2 rounded-full bg-blue-500",
                                                            title: "New",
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
            }
        }
    }
}

/// Compatibility alias delegating to [`DocsSidebar`].
#[component]
pub fn SidebarNav() -> Element {
    rsx! { DocsSidebar {} }
}

/// Shared grouped sidebar navigation list used by mobile drawers or standalone lists.
#[component]
pub fn SidebarNavList(#[props(default)] on_navigate: Option<EventHandler<()>>) -> Element {
    let current_route = use_route::<Route>().to_string();
    let current_path = current_route
        .split(['?', '#'])
        .next()
        .unwrap_or(&current_route)
        .trim_end_matches('/');
    let sections = nav_sections();

    rsx! {
        nav {
            class: "space-y-6",
            for section in sections.iter() {
                div {
                    key: "{section.title}",
                    class: "space-y-1.5",
                    h4 {
                        class: "px-2.5 text-xs font-semibold tracking-wider text-muted-foreground uppercase",
                        "{section.title}"
                    }
                    ul {
                        class: "space-y-0.5",
                        for item in section.items.iter() {
                            {
                                let is_active = current_path == item.path.trim_end_matches('/');
                                let link_cls = if is_active {
                                    "flex items-center justify-between rounded-md bg-accent px-2.5 py-1.5 text-sm font-medium text-accent-foreground transition-colors focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring"
                                } else {
                                    "flex items-center justify-between rounded-md px-2.5 py-1.5 text-sm text-muted-foreground transition-colors hover:bg-accent/60 hover:text-foreground aria-[current=page]:text-foreground focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring"
                                };
                                let path = item.path;
                                rsx! {
                                    li {
                                        key: "{item.path}",
                                        Link {
                                            to: path,
                                            class: "{link_cls}",
                                            "aria-current": is_active.then_some("page"),
                                            "data-active": is_active.then_some(""),
                                            onclick: move |_| {
                                                if let Some(cb) = on_navigate {
                                                    cb.call(());
                                                }
                                            },
                                            span { "{item.title}" }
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
