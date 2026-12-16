use dioxus::prelude::*;
use dioxus_icons::lucide::{GalleryHorizontal, Plus};
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Separator, SeparatorOrientation, button_variants,
};

use crate::components::command_menu::CommandMenu;
use crate::components::icons::{BrightnessIcon, GithubIcon};
use crate::components::main_nav::MainNav;
use crate::components::mobile_nav::MobileNav;
use crate::routes::Route;
use crate::theme::{use_layout, use_theme};

/// Sticky site header shared by the landing page and documentation layout.
#[component]
pub fn SiteHeader() -> Element {
    let mut theme = use_theme();
    let mut layout = use_layout();
    let is_dark = theme.is_dark();
    let mut mobile_open = use_signal(|| false);

    let github_link_class = button_variants(
        ButtonVariant::Ghost,
        ButtonSize::Icon,
        Some("size-8 shadow-none"),
    );
    let new_cta_class = button_variants(
        ButtonVariant::Default,
        ButtonSize::Sm,
        Some("h-[31px] rounded-lg"),
    );

    rsx! {
        header {
            class: "style-nova sticky top-0 z-50 w-full bg-background",
            div {
                class: "container-wrapper px-6 group-has-data-[slot=designer]/layout:max-w-none 3xl:fixed:px-0",
                div {
                    class: "flex h-(--header-height) items-center **:data-[slot=separator]:h-4! **:data-[slot=separator]:self-center! group-has-data-[slot=designer]/layout:fixed:max-w-none 3xl:fixed:container",

                    // Left: MobileNav + MainNav
                    MobileNav {
                        open: mobile_open,
                        class: "flex lg:hidden",
                    }
                    MainNav {
                        class: "hidden lg:flex",
                    }

                    // Right: CommandMenu, GitHubLink, LayoutToggle, ModeSwitcher, + New CTA
                    div {
                        class: "ml-auto flex items-center gap-2 md:flex-1 md:justify-end",
                        div {
                            class: "hidden w-full flex-1 md:flex md:w-auto md:flex-none",
                            CommandMenu {
                                on_open: move |_| mobile_open.set(false),
                            }
                        }

                        Separator {
                            orientation: SeparatorOrientation::Vertical,
                            class: "ml-2 hidden lg:block",
                        }

                        a {
                            class: "{github_link_class}",
                            "data-slot": "button",
                            href: "https://github.com/spanlane/shadcn-dioxus",
                            target: "_blank",
                            rel: "noreferrer",
                            aria_label: "shadcn-dioxus on GitHub",
                            GithubIcon { class: "size-4" }
                        }

                        Separator {
                            orientation: SeparatorOrientation::Vertical,
                            class: "hidden 3xl:flex",
                        }

                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            class: "hidden size-8 3xl:flex",
                            title: "Toggle layout",
                            on_click: move |_| layout.toggle(),
                            span { class: "sr-only", "Toggle layout" }
                            GalleryHorizontal { class: "size-4", "aria-hidden": "true" }
                        }

                        Separator {
                            orientation: SeparatorOrientation::Vertical,
                        }

                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            class: "group/toggle extend-touch-target size-8",
                            title: "Toggle theme",
                            aria_label: if is_dark { "Switch to light mode" } else { "Switch to dark mode" },
                            "data-gui-theme-toggle": "",
                            "data-theme-mode": if is_dark { "dark" } else { "light" },
                            on_click: move |_| theme.toggle(),
                            BrightnessIcon { class: "size-4.5" }
                            span { class: "sr-only", "Toggle theme" }
                        }

                        div {
                            class: "flex items-center gap-2 group-has-data-[slot=designer]/layout:hidden",
                            Separator {
                                orientation: SeparatorOrientation::Vertical,
                            }
                            Link {
                                to: Route::Create {},
                                class: "{new_cta_class}",
                                "data-slot": "button",
                                Plus { class: "size-3.5", "aria-hidden": "true" }
                                "New"
                            }
                        }
                    }
                }
            }
        }
    }
}
