#![deny(non_snake_case)]
#![forbid(unsafe_code)]

use dioxus::prelude::*;
use shadcn_dioxus::{
    Accordion, Alert, AlertDialog, Attachment, Avatar, Breadcrumb, Bubble, ButtonGroup, Calendar,
    Card, Carousel, Chart, Collapsible, Combobox, Command, ContextMenu, DataTable, DateField,
    DatePicker, DateRangeField, Dialog, Drawer, DropdownMenu, Empty, Field, HoverCard, InputGroup,
    InputOTP, Item, Kbd, Marker, Menubar, Message, MessageScroller, Meter, NativeSelect,
    NavigationMenu, Pagination, Popover, Questionnaire, RadioGroup, RangeCalendar, RatingGroup,
    Resizable, ScrollArea, Select, Sheet, Sidebar, Sonner, Table, Tabs, TimeField, TimeRangeField,
    Toast, ToggleGroup, Toolbar, Tooltip,
};
use shadcn_dioxus::{
    AccordionContent, AccordionItem, AccordionTrigger, ChartConfig, ChartContainer, ChartDatum,
    ChartTooltipIndicator, DataTableColumn, FieldControl, RowIdFn, Toaster, use_carousel,
    use_chart, use_combobox_anchor, use_drawer_handle, use_message_scroller, use_questionnaire,
    use_sidebar,
};

fn assert_fn<T>(_: T) {}
fn assert_type<T>() {}

#[test]
fn all_57_compound_namespaces_resolve_without_non_snake_case_warnings() {
    assert_fn(Accordion::Root);
    assert_fn(Accordion::Item);
    assert_fn(Accordion::Trigger);
    assert_fn(Accordion::Content);
    assert_type::<Accordion::RootProps>();

    assert_fn(Alert::Root);
    assert_fn(Alert::Title);
    assert_fn(Alert::Description);
    assert_fn(Alert::Action);

    assert_fn(AlertDialog::Root);
    assert_fn(AlertDialog::Trigger);
    assert_fn(AlertDialog::Portal);
    assert_fn(AlertDialog::Overlay);
    assert_fn(AlertDialog::Content);
    assert_fn(AlertDialog::Header);
    assert_fn(AlertDialog::Footer);
    assert_fn(AlertDialog::Media);
    assert_fn(AlertDialog::Title);
    assert_fn(AlertDialog::Description);
    assert_fn(AlertDialog::Action);
    assert_fn(AlertDialog::Cancel);

    assert_fn(Attachment::Root);
    assert_fn(Attachment::Media);
    assert_fn(Attachment::Content);
    assert_fn(Attachment::Title);
    assert_fn(Attachment::Description);
    assert_fn(Attachment::Actions);
    assert_fn(Attachment::Action);
    assert_fn(Attachment::Trigger);
    assert_fn(Attachment::Group);

    assert_fn(Avatar::Root);
    assert_fn(Avatar::Image);
    assert_fn(Avatar::Fallback);
    assert_fn(Avatar::Badge);
    assert_fn(Avatar::Group);
    assert_fn(Avatar::GroupCount);

    assert_fn(Breadcrumb::Root);
    assert_fn(Breadcrumb::List);
    assert_fn(Breadcrumb::Item);
    assert_fn(Breadcrumb::Link);
    assert_fn(Breadcrumb::Page);
    assert_fn(Breadcrumb::Separator);
    assert_fn(Breadcrumb::Ellipsis);

    assert_fn(Bubble::Group);
    assert_fn(Bubble::Root);
    assert_fn(Bubble::Content);
    assert_fn(Bubble::Reactions);

    assert_fn(ButtonGroup::Root);
    assert_fn(ButtonGroup::Text);
    assert_fn(ButtonGroup::Separator);

    assert_fn(Calendar::Root);
    assert_fn(Calendar::Header);
    assert_fn(Calendar::Heading);
    assert_fn(Calendar::PrevButton);
    assert_fn(Calendar::NextButton);
    assert_fn(Calendar::Grid);
    assert_fn(Calendar::GridHead);
    assert_fn(Calendar::GridBody);
    assert_fn(Calendar::GridRow);
    assert_fn(Calendar::HeadCell);
    assert_fn(Calendar::Cell);
    assert_fn(Calendar::Day);
    assert_fn(Calendar::MonthSelect);
    assert_fn(Calendar::YearSelect);

    assert_fn(Card::Root);
    assert_fn(Card::Header);
    assert_fn(Card::Title);
    assert_fn(Card::Description);
    assert_fn(Card::Action);
    assert_fn(Card::Content);
    assert_fn(Card::Footer);

    assert_fn(Carousel::Root);
    assert_fn(Carousel::Content);
    assert_fn(Carousel::Item);
    assert_fn(Carousel::Previous);
    assert_fn(Carousel::Next);
    assert_fn(Carousel::use_carousel);

    assert_fn(Chart::Container);
    assert_fn(Chart::Style);
    assert_fn(Chart::Tooltip);
    assert_fn(Chart::TooltipContent);
    assert_fn(Chart::Legend);
    assert_fn(Chart::LegendContent);
    assert_type::<Chart::Config>();
    assert_type::<Chart::Datum>();
    assert_type::<Chart::Dataset>();
    assert_type::<Chart::Color>();
    assert_type::<Chart::SeriesConfig>();
    assert_type::<Chart::ThemeColors>();
    assert_type::<Chart::Context>();
    assert_type::<Chart::TooltipIndicator>();
    assert_type::<Chart::LegendAlign>();
    assert_fn(Chart::use_chart);
    assert_fn(Chart::try_use_chart);

    assert_fn(Collapsible::Root);
    assert_fn(Collapsible::Trigger);
    assert_fn(Collapsible::Content);

    assert_fn(Combobox::Root);
    assert_fn(Combobox::Value);
    assert_fn(Combobox::Trigger);
    assert_fn(Combobox::Clear);
    assert_fn(Combobox::Input);
    assert_fn(Combobox::Content);
    assert_fn(Combobox::List);
    assert_fn(Combobox::Item);
    assert_fn(Combobox::Group);
    assert_fn(Combobox::Label);
    assert_fn(Combobox::Collection);
    assert_fn(Combobox::Empty);
    assert_fn(Combobox::Separator);
    assert_fn(Combobox::Chips);
    assert_fn(Combobox::Chip);
    assert_fn(Combobox::ChipsInput);
    assert_fn(Combobox::use_anchor);

    assert_fn(Command::Root);
    assert_fn(Command::Dialog);
    assert_fn(Command::Input);
    assert_fn(Command::List);
    assert_fn(Command::Empty);
    assert_fn(Command::Group);
    assert_fn(Command::Separator);
    assert_fn(Command::Item);
    assert_fn(Command::Shortcut);

    assert_fn(ContextMenu::Root);
    assert_fn(ContextMenu::Trigger);
    assert_fn(ContextMenu::Group);
    assert_fn(ContextMenu::Portal);
    assert_fn(ContextMenu::Sub);
    assert_fn(ContextMenu::RadioGroup);
    assert_fn(ContextMenu::Content);
    assert_fn(ContextMenu::Item);
    assert_fn(ContextMenu::SubTrigger);
    assert_fn(ContextMenu::SubContent);
    assert_fn(ContextMenu::CheckboxItem);
    assert_fn(ContextMenu::RadioItem);
    assert_fn(ContextMenu::Label);
    assert_fn(ContextMenu::Separator);
    assert_fn(ContextMenu::Shortcut);

    assert_fn(DataTable::ColumnHeader);
    assert_fn(DataTable::Toolbar);
    assert_fn(DataTable::Pagination);

    assert_fn(DateField::Root);
    assert_fn(DateField::Label);
    assert_fn(DateField::Input);
    assert_fn(DateField::Segment);

    assert_fn(DatePicker::Root);
    assert_fn(DatePicker::Range);
    assert_type::<DatePicker::RangeProps>();

    assert_fn(DateRangeField::Root);
    assert_fn(DateRangeField::Label);
    assert_fn(DateRangeField::Input);
    assert_fn(DateRangeField::StartInput);
    assert_fn(DateRangeField::EndInput);
    assert_fn(DateRangeField::Segment);
    assert_type::<DateRangeField::StartInputProps>();
    assert_type::<DateRangeField::EndInputProps>();

    assert_fn(Dialog::Root);
    assert_fn(Dialog::Trigger);
    assert_fn(Dialog::Portal);
    assert_fn(Dialog::Close);
    assert_fn(Dialog::Overlay);
    assert_fn(Dialog::Content);
    assert_fn(Dialog::Header);
    assert_fn(Dialog::Footer);
    assert_fn(Dialog::Title);
    assert_fn(Dialog::Description);

    assert_fn(Drawer::Root);
    assert_fn(Drawer::NestedRoot);
    assert_fn(Drawer::Outlet);
    assert_fn(Drawer::Trigger);
    assert_fn(Drawer::Portal);
    assert_fn(Drawer::Close);
    assert_fn(Drawer::Overlay);
    assert_fn(Drawer::SwipeArea);
    assert_fn(Drawer::SwipeHandle);
    assert_fn(Drawer::Content);
    assert_fn(Drawer::Header);
    assert_fn(Drawer::Footer);
    assert_fn(Drawer::Title);
    assert_fn(Drawer::Description);

    assert_fn(DropdownMenu::Root);
    assert_fn(DropdownMenu::Portal);
    assert_fn(DropdownMenu::Trigger);
    assert_fn(DropdownMenu::Content);
    assert_fn(DropdownMenu::Group);
    assert_fn(DropdownMenu::Item);
    assert_fn(DropdownMenu::CheckboxItem);
    assert_fn(DropdownMenu::RadioGroup);
    assert_fn(DropdownMenu::RadioItem);
    assert_fn(DropdownMenu::Label);
    assert_fn(DropdownMenu::Separator);
    assert_fn(DropdownMenu::Shortcut);
    assert_fn(DropdownMenu::Sub);
    assert_fn(DropdownMenu::SubTrigger);
    assert_fn(DropdownMenu::SubContent);

    assert_fn(Empty::Root);
    assert_fn(Empty::Header);
    assert_fn(Empty::Media);
    assert_fn(Empty::Title);
    assert_fn(Empty::Description);
    assert_fn(Empty::Content);

    assert_fn(Field::Set);
    assert_fn(Field::Legend);
    assert_fn(Field::Group);
    assert_fn(Field::Root);
    assert_fn(Field::Content);
    assert_fn(Field::Label);
    assert_fn(Field::Title);
    assert_fn(Field::Description);
    assert_fn(Field::Separator);
    assert_fn(Field::Error);

    assert_fn(HoverCard::Root);
    assert_fn(HoverCard::Trigger);
    assert_fn(HoverCard::Content);

    assert_fn(InputGroup::Root);
    assert_fn(InputGroup::Addon);
    assert_fn(InputGroup::Button);
    assert_fn(InputGroup::Text);
    assert_fn(InputGroup::Input);
    assert_fn(InputGroup::Textarea);

    assert_fn(InputOTP::Root);
    assert_fn(InputOTP::Group);
    assert_fn(InputOTP::Slot);
    assert_fn(InputOTP::Separator);

    assert_fn(Item::Group);
    assert_fn(Item::Separator);
    assert_fn(Item::Root);
    assert_fn(Item::Media);
    assert_fn(Item::Content);
    assert_fn(Item::Title);
    assert_fn(Item::Description);
    assert_fn(Item::Actions);
    assert_fn(Item::Header);
    assert_fn(Item::Footer);

    assert_fn(Kbd::Root);
    assert_fn(Kbd::Group);

    assert_fn(Marker::Root);
    assert_fn(Marker::Icon);
    assert_fn(Marker::Content);

    assert_fn(Menubar::Root);
    assert_fn(Menubar::Menu);
    assert_fn(Menubar::Group);
    assert_fn(Menubar::Portal);
    assert_fn(Menubar::RadioGroup);
    assert_fn(Menubar::Trigger);
    assert_fn(Menubar::Content);
    assert_fn(Menubar::Item);
    assert_fn(Menubar::CheckboxItem);
    assert_fn(Menubar::RadioItem);
    assert_fn(Menubar::Label);
    assert_fn(Menubar::Separator);
    assert_fn(Menubar::Shortcut);
    assert_fn(Menubar::Sub);
    assert_fn(Menubar::SubTrigger);
    assert_fn(Menubar::SubContent);

    assert_fn(Message::Group);
    assert_fn(Message::Root);
    assert_fn(Message::Avatar);
    assert_fn(Message::Content);
    assert_fn(Message::Header);
    assert_fn(Message::Footer);

    assert_fn(MessageScroller::Provider);
    assert_fn(MessageScroller::Root);
    assert_fn(MessageScroller::Viewport);
    assert_fn(MessageScroller::Content);
    assert_fn(MessageScroller::Item);
    assert_fn(MessageScroller::Button);

    assert_fn(Meter::Root);
    assert_fn(Meter::Indicator);

    assert_fn(NativeSelect::Root);
    assert_fn(NativeSelect::Option);
    assert_fn(NativeSelect::OptGroup);

    assert_fn(NavigationMenu::Root);
    assert_fn(NavigationMenu::List);
    assert_fn(NavigationMenu::Item);
    assert_fn(NavigationMenu::Trigger);
    assert_fn(NavigationMenu::Content);
    assert_fn(NavigationMenu::Positioner);
    assert_fn(NavigationMenu::Viewport);
    assert_fn(NavigationMenu::Link);
    assert_fn(NavigationMenu::Indicator);

    assert_fn(Pagination::Root);
    assert_fn(Pagination::StatefulRoot);
    assert_type::<Pagination::StatefulRootProps>();
    assert_fn(Pagination::Content);
    assert_fn(Pagination::Item);
    assert_fn(Pagination::Link);
    assert_fn(Pagination::Previous);
    assert_fn(Pagination::Next);
    assert_fn(Pagination::Ellipsis);
    assert_fn(Pagination::Page);
    assert_fn(Pagination::PrevButton);
    assert_fn(Pagination::NextButton);

    assert_fn(Popover::Root);
    assert_fn(Popover::Trigger);
    assert_fn(Popover::Content);
    assert_fn(Popover::Anchor);
    assert_fn(Popover::Header);
    assert_fn(Popover::Title);
    assert_fn(Popover::Description);

    assert_fn(Questionnaire::Root);
    assert_fn(Questionnaire::Progress);
    assert_fn(Questionnaire::Item);
    assert_fn(Questionnaire::Title);
    assert_fn(Questionnaire::Description);
    assert_fn(Questionnaire::Choices);
    assert_fn(Questionnaire::Choice);
    assert_fn(Questionnaire::ChoiceDescription);
    assert_fn(Questionnaire::Input);
    assert_fn(Questionnaire::Error);
    assert_fn(Questionnaire::Actions);
    assert_fn(Questionnaire::Previous);
    assert_fn(Questionnaire::Skip);
    assert_fn(Questionnaire::Next);
    assert_fn(Questionnaire::Submit);

    assert_fn(RadioGroup::Root);
    assert_fn(RadioGroup::Item);

    assert_fn(RangeCalendar::Root);
    assert_fn(RangeCalendar::Header);
    assert_fn(RangeCalendar::Heading);
    assert_fn(RangeCalendar::PrevButton);
    assert_fn(RangeCalendar::NextButton);
    assert_fn(RangeCalendar::Grid);
    assert_fn(RangeCalendar::GridHead);
    assert_fn(RangeCalendar::GridBody);
    assert_fn(RangeCalendar::GridRow);
    assert_fn(RangeCalendar::HeadCell);
    assert_fn(RangeCalendar::Cell);
    assert_fn(RangeCalendar::Day);

    assert_fn(RatingGroup::Root);
    assert_fn(RatingGroup::Item);

    assert_fn(Resizable::PanelGroup);
    assert_fn(Resizable::Panel);
    assert_fn(Resizable::Handle);

    assert_fn(ScrollArea::Root);
    assert_fn(ScrollArea::ScrollBar);
    assert_fn(ScrollArea::Scrollbar);
    assert_type::<ScrollArea::ScrollBarProps>();
    assert_type::<ScrollArea::ScrollbarProps>();

    assert_fn(Select::Root);
    assert_fn(Select::Group);
    assert_fn(Select::Value);
    assert_fn(Select::Trigger);
    assert_fn(Select::Content);
    assert_fn(Select::Label);
    assert_fn(Select::Item);
    assert_fn(Select::Separator);
    assert_fn(Select::ScrollUpButton);
    assert_fn(Select::ScrollDownButton);

    assert_fn(Sheet::Root);
    assert_fn(Sheet::Trigger);
    assert_fn(Sheet::Close);
    assert_fn(Sheet::Portal);
    assert_fn(Sheet::Overlay);
    assert_fn(Sheet::Content);
    assert_fn(Sheet::Header);
    assert_fn(Sheet::Footer);
    assert_fn(Sheet::Title);
    assert_fn(Sheet::Description);

    assert_fn(Sidebar::Provider);
    assert_fn(Sidebar::Root);
    assert_fn(Sidebar::Trigger);
    assert_fn(Sidebar::Rail);
    assert_fn(Sidebar::Inset);
    assert_fn(Sidebar::Input);
    assert_fn(Sidebar::Header);
    assert_fn(Sidebar::Footer);
    assert_fn(Sidebar::Separator);
    assert_fn(Sidebar::Content);
    assert_fn(Sidebar::Group);
    assert_fn(Sidebar::GroupLabel);
    assert_fn(Sidebar::GroupAction);
    assert_fn(Sidebar::GroupContent);
    assert_fn(Sidebar::Menu);
    assert_fn(Sidebar::MenuItem);
    assert_fn(Sidebar::MenuButton);
    assert_fn(Sidebar::MenuAction);
    assert_fn(Sidebar::MenuBadge);
    assert_fn(Sidebar::MenuSkeleton);
    assert_fn(Sidebar::MenuSub);
    assert_fn(Sidebar::MenuSubItem);
    assert_fn(Sidebar::MenuSubButton);
    assert_fn(Sidebar::use_sidebar);
    assert_fn(Sidebar::try_use_sidebar);

    assert_fn(Sonner::Toaster);
    assert_type::<Sonner::ToasterProps>();
    let _: fn(String, Option<Sonner::Options>) -> Sonner::Id = Sonner::toast::success;
    assert_type::<Sonner::Theme>();
    assert_type::<Sonner::Icons>();
    assert_type::<Sonner::ScopedToaster>();
    assert_type::<Sonner::ActionData>();
    assert_type::<Sonner::ActionEvent>();
    assert_type::<Sonner::Config>();
    assert_type::<Sonner::Direction>();
    assert_type::<Sonner::Id>();
    assert_type::<Sonner::Item>();
    assert_type::<Sonner::Offset>();
    assert_type::<Sonner::Options>();
    assert_type::<Sonner::Phase>();
    assert_type::<Sonner::Position>();
    assert_type::<Sonner::Runtime>();
    assert_type::<Sonner::Type>();
    assert_type::<Sonner::Update>();
    assert_type::<Sonner::PortalHost>();
    assert_fn(Sonner::use_runtime);
    assert_fn(Sonner::use_runtime_for);

    assert_fn(Table::Root);
    assert_fn(Table::Header);
    assert_fn(Table::Body);
    assert_fn(Table::Footer);
    assert_fn(Table::Row);
    assert_fn(Table::Head);
    assert_fn(Table::Cell);
    assert_fn(Table::Caption);

    assert_fn(Tabs::Root);
    assert_fn(Tabs::List);
    assert_fn(Tabs::Trigger);
    assert_fn(Tabs::Content);

    assert_fn(TimeField::Root);
    assert_fn(TimeField::Label);
    assert_fn(TimeField::Input);
    assert_fn(TimeField::Segment);

    assert_fn(TimeRangeField::Root);
    assert_fn(TimeRangeField::Label);
    assert_fn(TimeRangeField::Input);
    assert_fn(TimeRangeField::StartInput);
    assert_fn(TimeRangeField::EndInput);
    assert_fn(TimeRangeField::Segment);
    assert_type::<TimeRangeField::StartInputProps>();
    assert_type::<TimeRangeField::EndInputProps>();

    assert_fn(Toast::Provider);
    assert_fn(Toast::Portal);
    assert_fn(Toast::Viewport);
    assert_fn(Toast::Positioner);
    assert_fn(Toast::Arrow);
    assert_fn(Toast::Root);
    assert_fn(Toast::Content);
    assert_fn(Toast::Title);
    assert_fn(Toast::Description);
    assert_fn(Toast::Action);
    assert_fn(Toast::Close);
    assert_fn(Toast::Toaster);
    assert_fn(Toast::toast);
    assert_fn(Toast::create_manager);
    assert_fn(Toast::use_manager);
    assert_type::<Toast::Manager>();
    assert_type::<Toast::Options>();
    assert_type::<Toast::ActionData>();
    assert_type::<Toast::Position>();
    assert_type::<Toast::Priority>();
    assert_type::<Toast::PromiseState>();
    assert_type::<Toast::PositionerConfig>();
    assert_type::<Toast::TransitionStatus>();
    assert_type::<Toast::SwipeDirection>();
    let _: &str = Toast::DEFAULT_TOAST_ID;

    assert_fn(ToggleGroup::Root);
    assert_fn(ToggleGroup::Item);

    assert_fn(Toolbar::Root);
    assert_fn(Toolbar::Button);
    assert_fn(Toolbar::Link);
    assert_fn(Toolbar::Separator);
    assert_fn(Toolbar::ToggleGroup);
    assert_fn(Toolbar::ToggleItem);

    assert_fn(Tooltip::Provider);
    assert_fn(Tooltip::Root);
    assert_fn(Tooltip::Trigger);
    assert_fn(Tooltip::Content);
}

#[derive(Clone, PartialEq)]
struct SampleRow {
    id: &'static str,
    label: &'static str,
}

fn sample_row_id(row: &SampleRow) -> String {
    row.id.to_string()
}

fn sample_row_label(row: &SampleRow) -> String {
    row.label.to_string()
}

#[component]
fn NamespaceAndFlatCoexistenceDemo() -> Element {
    let rows = vec![SampleRow {
        id: "1",
        label: "Alpha",
    }];
    let columns = vec![DataTableColumn::new("label", "Label", sample_row_label)];

    rsx! {
        Accordion::Root {
            Accordion::Item {
                value: "a",
                Accordion::Trigger { "Namespaced Trigger" }
                Accordion::Content { "Namespaced Content" }
            }
        }
        Accordion {
            AccordionItem {
                value: "b",
                AccordionTrigger { "Flat Trigger" }
                AccordionContent { "Flat Content" }
            }
        }
        DataTable::Root::<SampleRow> {
            data: rows,
            columns,
            row_id: RowIdFn(sample_row_id),
        }
    }
}

#[test]
fn namespace_flat_coexistence_and_generic_data_table_compile() {
    let _ = NamespaceAndFlatCoexistenceDemo;
}

#[test]
fn option_b_external_engine_and_hook_namespaces_resolve_with_flat_coexistence() {
    // Chart
    let _namespaced_cfg: Chart::Config = ChartConfig::new();
    let _namespaced_datum: Chart::Datum = ChartDatum::new("Jan");
    let _namespaced_ind: Chart::TooltipIndicator = ChartTooltipIndicator::Dot;
    assert_fn(Chart::Container);
    assert_fn(ChartContainer);
    assert_fn(Chart::use_chart);
    assert_fn(use_chart);

    // Field
    assert_fn(Field::Control);
    assert_fn(FieldControl);
    assert_type::<Field::ControlProps>();
    assert_type::<Field::Orientation>();
    assert_type::<Field::LegendVariant>();
    assert_type::<Field::ErrorLiveMode>();
    assert_fn(Field::use_control);

    // DataTable
    let _col: DataTable::Column<SampleRow> =
        DataTableColumn::new("label", "Label", sample_row_label);
    let _row_id: DataTable::RowIdFn<SampleRow> = RowIdFn(sample_row_id);
    assert_type::<DataTable::Align>();
    assert_type::<DataTable::State>();
    assert_type::<DataTable::ColumnVisibilityItem>();
    assert_type::<DataTable::CellRenderer<SampleRow>>();
    assert_type::<DataTable::SortingState>();
    assert_type::<DataTable::SortDirection>();
    assert_type::<DataTable::ColumnFilter>();
    assert_type::<DataTable::ColumnVisibilityState>();
    assert_type::<DataTable::PaginationState>();
    assert_type::<DataTable::RowSelectionState>();
    assert_type::<DataTable::Labels>();
    assert_type::<DataTable::TextDirection>();

    // Sonner & Toast
    assert_fn(Sonner::Toaster);
    assert_fn(Toaster);
    let _: fn(String, Option<Sonner::Options>) -> Sonner::Id = Sonner::toast::success;
    assert_fn(Toast::toast);

    // Hook families
    assert_fn(Sidebar::use_sidebar);
    assert_fn(use_sidebar);
    assert_fn(Carousel::use_carousel);
    assert_fn(use_carousel);
    assert_fn(Drawer::use_handle::<()>);
    assert_fn(use_drawer_handle::<()>);
    assert_fn(Drawer::use_payload::<()>);
    assert_fn(Combobox::use_anchor);
    assert_fn(use_combobox_anchor);
    assert_fn(MessageScroller::use_scroller);
    assert_fn(use_message_scroller);
    assert_fn(MessageScroller::use_scrollable);
    assert_fn(MessageScroller::use_visibility);
    assert_fn(Questionnaire::use_questionnaire);
    assert_fn(use_questionnaire);
}
