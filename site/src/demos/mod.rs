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
    "alert-demo" => alert_demo::AlertDemo,
    "aspect-ratio-demo" => aspect_ratio_demo::AspectRatioDemo,
    "badge-demo" => badge_demo::BadgeDemo,
    "breadcrumb-demo" => breadcrumb_demo::BreadcrumbDemo,
    "bubble-demo" => bubble_demo::BubbleDemo,
    "button-demo" => button_demo::ButtonDemo,
    "card-demo" => card_demo::CardDemo,
    "direction-demo" => direction_demo::DirectionDemo,
    "empty-demo" => empty_demo::EmptyDemo,
    "input-demo" => input_demo::InputDemo,
    "kbd-demo" => kbd_demo::KbdDemo,
    "label-demo" => label_demo::LabelDemo,
    "marker-demo" => marker_demo::MarkerDemo,
    "message-demo" => message_demo::MessageDemo,
    "native-select-demo" => native_select_demo::NativeSelectDemo,
    "separator-demo" => separator_demo::SeparatorDemo,
    "skeleton-demo" => skeleton_demo::SkeletonDemo,
    "spinner-demo" => spinner_demo::SpinnerDemo,
    "table-demo" => table_demo::TableDemo,
    "textarea-demo" => textarea_demo::TextareaDemo,
    "toggle-demo" => toggle_demo::ToggleDemo,
    "typography-demo" => typography_demo::TypographyDemo,
}
