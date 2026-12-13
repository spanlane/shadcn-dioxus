pub mod active_theme;
pub mod callout;
#[cfg(feature = "demo-examples")]
pub mod cards;
pub mod code_block;
pub mod command_menu;
pub mod component_preview;
pub mod component_source;
pub mod copy_button;
pub mod doc_page_header;
pub mod doc_renderer;
pub mod docs_copy_page;
pub mod docs_layout;
pub mod docs_toc;
pub mod examples_nav;
pub mod icons;
pub mod language_selector;
pub mod main_nav;
pub mod mobile_nav;
pub mod page_head;
pub mod page_header;
pub mod sidebar_nav;
pub mod site_footer;
pub mod site_header;
pub mod theme_selector;

pub use active_theme::{ActiveTheme, ActiveThemeContext, use_active_theme};
pub use callout::Callout;
#[cfg(feature = "demo-examples")]
pub use cards::CardsDemo;
#[cfg(not(feature = "demo-examples"))]
mod cards_disabled {
    use dioxus::prelude::*;

    #[component]
    pub fn CardsDemo() -> Element {
        rsx! {
            div {
                class: "text-sm text-muted-foreground p-6",
                "Cards showcase disabled in current feature build (enable `demo-examples`)."
            }
        }
    }
}
#[cfg(not(feature = "demo-examples"))]
pub use cards_disabled::CardsDemo;
pub use code_block::{CodeBlock, CodeCollapsibleWrapper, CodeTabs};
pub use command_menu::CommandMenu;
pub use component_preview::ComponentPreview;
pub use component_source::ComponentSource;
pub use copy_button::{CopyButton, copy_to_clipboard_with_fallback};
pub use doc_page_header::DocPageHeader;
pub use doc_renderer::DocRenderer;
pub use docs_copy_page::DocsCopyPage;
pub use docs_layout::{AppLayout, DocPageShell, DocsLayout, DocsPager};
pub use docs_toc::DocsTableOfContents;
pub use examples_nav::ExamplesNav;
pub use language_selector::{
    LANGUAGE_OPTIONS, Language, LanguageContext, LanguageProvider, LanguageSelector, Translations,
    use_current_language, use_language_context,
};
pub use main_nav::MainNav;
pub use mobile_nav::MobileNav;
pub use page_head::PageHead;
pub use page_header::{
    Announcement, PageActions, PageHeader, PageHeaderDescription, PageHeaderHeading, PageNav,
};
pub use sidebar_nav::{DocsSidebar, SidebarNav, SidebarNavList};
pub use site_footer::SiteFooter;
pub use site_header::SiteHeader;
pub use theme_selector::ThemeSelector;
