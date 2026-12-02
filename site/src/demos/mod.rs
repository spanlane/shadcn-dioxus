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
    "alert-dialog-demo" => alert_dialog_demo::AlertDialogDemo,
    "aspect-ratio-demo" => aspect_ratio_demo::AspectRatioDemo,
    "attachment-demo" => attachment_demo::AttachmentDemo,
    "avatar-demo" => avatar_demo::AvatarDemo,
    "badge-demo" => badge_demo::BadgeDemo,
    "breadcrumb-demo" => breadcrumb_demo::BreadcrumbDemo,
    "bubble-demo" => bubble_demo::BubbleDemo,
    "button-demo" => button_demo::ButtonDemo,
    "button-group-demo" => button_group_demo::ButtonGroupDemo,
    "calendar-demo" => calendar_demo::CalendarDemo,
    "card-demo" => card_demo::CardDemo,
    "carousel-demo" => carousel_demo::CarouselDemo,
    "chart-demo" => chart_demo::ChartDemo,
    "checkbox-demo" => checkbox_demo::CheckboxDemo,
    "collapsible-demo" => collapsible_demo::CollapsibleDemo,
    "combobox-demo" => combobox_demo::ComboboxDemo,
    "command-demo" => command_demo::CommandDemo,
    "context-menu-demo" => context_menu_demo::ContextMenuDemo,
    "data-table-demo" => data_table_demo::DataTableDemo,
    "date-field-demo" => date_field_demo::DateFieldDemo,
    "date-picker-demo" => date_picker_demo::DatePickerDemo,
    "date-range-field-demo" => date_range_field_demo::DateRangeFieldDemo,
    "dialog-demo" => dialog_demo::DialogDemo,
    "direction-demo" => direction_demo::DirectionDemo,
    "drawer-demo" => drawer_demo::DrawerDemo,
    "dropdown-menu-demo" => dropdown_menu_demo::DropdownMenuDemo,
    "empty-demo" => empty_demo::EmptyDemo,
    "field-demo" => field_demo::FieldDemo,
    "forms-demo" => forms_demo::FormsDemo,
    "hover-card-demo" => hover_card_demo::HoverCardDemo,
    "input-demo" => input_demo::InputDemo,
    "input-group-demo" => input_group_demo::InputGroupDemo,
    "input-otp-demo" => input_otp_demo::InputOtpDemo,
    "item-demo" => item_demo::ItemDemo,
    "kbd-demo" => kbd_demo::KbdDemo,
    "label-demo" => label_demo::LabelDemo,
    "marker-demo" => marker_demo::MarkerDemo,
    "menubar-demo" => menubar_demo::MenubarDemo,
    "message-demo" => message_demo::MessageDemo,
    "message-scroller-demo" => message_scroller_demo::MessageScrollerDemo,
    "meter-demo" => meter_demo::MeterDemo,
    "native-select-demo" => native_select_demo::NativeSelectDemo,
    "navigation-menu-demo" => navigation_menu_demo::NavigationMenuDemo,
    "pagination-demo" => pagination_demo::PaginationDemo,
    "popover-demo" => popover_demo::PopoverDemo,
    "progress-demo" => progress_demo::ProgressDemo,
    "questionnaire-demo" => questionnaire_demo::QuestionnaireDemo,
    "radio-group-demo" => radio_group_demo::RadioGroupDemo,
    "range-calendar-demo" => range_calendar_demo::RangeCalendarDemo,
    "rating-group-demo" => rating_group_demo::RatingGroupDemo,
    "resizable-demo" => resizable_demo::ResizableDemo,
    "scroll-area-demo" => scroll_area_demo::ScrollAreaDemo,
    "select-demo" => select_demo::SelectDemo,
    "separator-demo" => separator_demo::SeparatorDemo,
    "sheet-demo" => sheet_demo::SheetDemo,
    "sidebar-demo" => sidebar_demo::SidebarDemo,
    "skeleton-demo" => skeleton_demo::SkeletonDemo,
    "slider-demo" => slider_demo::SliderDemo,
    "sonner-demo" => sonner_demo::SonnerDemo,
    "spinner-demo" => spinner_demo::SpinnerDemo,
    "switch-demo" => switch_demo::SwitchDemo,
    "table-demo" => table_demo::TableDemo,
    "tabs-demo" => tabs_demo::TabsDemo,
    "textarea-demo" => textarea_demo::TextareaDemo,
    "time-field-demo" => time_field_demo::TimeFieldDemo,
    "time-range-field-demo" => time_range_field_demo::TimeRangeFieldDemo,
    "toast-demo" => toast_demo::ToastDemo,
    "toggle-demo" => toggle_demo::ToggleDemo,
    "toggle-group-demo" => toggle_group_demo::ToggleGroupDemo,
    "toolbar-demo" => toolbar_demo::ToolbarDemo,
    "tooltip-demo" => tooltip_demo::TooltipDemo,
    "typography-demo" => typography_demo::TypographyDemo,
}
