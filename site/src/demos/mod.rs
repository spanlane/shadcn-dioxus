use dioxus::prelude::*;

macro_rules! register_demos {
    ($( $name:literal => $module:ident :: $component:ident ),* $(,)?) => {
        $( pub mod $module; )*

        pub fn render_demo(name: &str) -> Element {
            match name {
                $( $name => rsx! { $module::$component {} }, )*
                _ => rsx! {
                    div {
                        class: "text-sm text-muted-foreground",
                        "Interactive demo not found for `{name}`."
                    }
                },
            }
        }

        pub fn demo_source(name: &str) -> Option<&'static str> {
            match name {
                $( $name => Some(include_str!(concat!(stringify!($module), ".rs"))), )*
                _ => None,
            }
        }

        pub fn demo_filename(name: &str) -> &'static str {
            match name {
                $( $name => concat!(stringify!($module), ".rs"), )*
                _ => "demo.rs",
            }
        }
    };
}

register_demos! {
    "button-demo" => button_demo::ButtonDemo,
}
