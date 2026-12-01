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
    "accordion-demo" => accordion_demo::AccordionDemo,
    "alert-demo" => alert_demo::AlertDemo,
    "aspect-ratio-demo" => aspect_ratio_demo::AspectRatioDemo,
    "attachment-demo" => attachment_demo::AttachmentDemo,
    "avatar-demo" => avatar_demo::AvatarDemo,
    "badge-demo" => badge_demo::BadgeDemo,
    "breadcrumb-demo" => breadcrumb_demo::BreadcrumbDemo,
    "bubble-demo" => bubble_demo::BubbleDemo,
    "button-demo" => button_demo::ButtonDemo,
    "button-group-demo" => button_group_demo::ButtonGroupDemo,
    "card-demo" => card_demo::CardDemo,
    "checkbox-demo" => checkbox_demo::CheckboxDemo,
    "collapsible-demo" => collapsible_demo::CollapsibleDemo,
    "direction-demo" => direction_demo::DirectionDemo,
    "empty-demo" => empty_demo::EmptyDemo,
    "field-demo" => field_demo::FieldDemo,
    "input-demo" => input_demo::InputDemo,
    "input-group-demo" => input_group_demo::InputGroupDemo,
    "input-otp-demo" => input_otp_demo::InputOtpDemo,
    "item-demo" => item_demo::ItemDemo,
    "kbd-demo" => kbd_demo::KbdDemo,
    "label-demo" => label_demo::LabelDemo,
    "marker-demo" => marker_demo::MarkerDemo,
    "message-demo" => message_demo::MessageDemo,
    "native-select-demo" => native_select_demo::NativeSelectDemo,
    "progress-demo" => progress_demo::ProgressDemo,
    "radio-group-demo" => radio_group_demo::RadioGroupDemo,
    "separator-demo" => separator_demo::SeparatorDemo,
    "skeleton-demo" => skeleton_demo::SkeletonDemo,
    "slider-demo" => slider_demo::SliderDemo,
    "spinner-demo" => spinner_demo::SpinnerDemo,
    "switch-demo" => switch_demo::SwitchDemo,
    "table-demo" => table_demo::TableDemo,
    "tabs-demo" => tabs_demo::TabsDemo,
    "textarea-demo" => textarea_demo::TextareaDemo,
    "toggle-demo" => toggle_demo::ToggleDemo,
    "toggle-group-demo" => toggle_group_demo::ToggleGroupDemo,
    "typography-demo" => typography_demo::TypographyDemo,
}
