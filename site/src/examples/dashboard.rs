use std::collections::HashSet;

use dioxus::prelude::*;
use shadcn_dioxus::icons::{
    ChevronDown, ChevronLeft, ChevronRight, CircleCheck, Loader2, MoreHorizontal, Search,
};
use shadcn_dioxus::{
    AreaChart, Avatar, AvatarFallback, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant,
    Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
    ChartConfig, ChartContainer, ChartDatum, ChartTooltip, ChartTooltipIndicator, Checkbox,
    CheckedState, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerDirection,
    DrawerFooter, DrawerHeader, DrawerTitle, DropdownMenu, DropdownMenuAlign,
    DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuLabel, DropdownMenuSeparator, DropdownMenuSide,
    DropdownMenuTrigger, Input, Label, Select, SelectAlign, SelectContent, SelectItem,
    SelectPosition, SelectSide, SelectTrigger, SelectTriggerSize, SelectValue, Separator, Sidebar,
    SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupContent,
    SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuAction,
    SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem, SidebarProvider, SidebarVariant,
    Table, TableBody, TableCell, TableHead, TableHeader, TableRow, Tabs, TabsContent, TabsList,
    TabsTrigger, ToggleGroup, ToggleGroupItem, ToggleGroupMode, ToggleVariant,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TimeRange {
    Days90,
    Days30,
    Days7,
}

impl TimeRange {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Days90 => "90d",
            Self::Days30 => "30d",
            Self::Days7 => "7d",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Days90 => "Last 3 months",
            Self::Days30 => "Last 30 days",
            Self::Days7 => "Last 7 days",
        }
    }

    fn from_str(value: &str) -> Option<Self> {
        match value {
            "90d" => Some(Self::Days90),
            "30d" => Some(Self::Days30),
            "7d" => Some(Self::Days7),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DocumentRow {
    id: u32,
    header: String,
    section_type: String,
    status: String,
    target: String,
    limit: String,
    reviewer: String,
}

fn seed_document_rows() -> Vec<DocumentRow> {
    let raw: &[(u32, &str, &str, &str, &str, &str, &str)] = &[
        (1, "Cover page", "Cover page", "In Process", "18", "5", "Eddie Lake"),
        (2, "Table of contents", "Table of contents", "Done", "29", "24", "Eddie Lake"),
        (3, "Executive summary", "Narrative", "Done", "10", "13", "Eddie Lake"),
        (4, "Technical approach", "Narrative", "Done", "27", "23", "Jamik Tashpulatov"),
        (5, "Design", "Narrative", "In Process", "2", "16", "Jamik Tashpulatov"),
        (6, "Capabilities", "Narrative", "In Process", "20", "8", "Jamik Tashpulatov"),
        (7, "Integration with existing systems", "Narrative", "In Process", "19", "21", "Jamik Tashpulatov"),
        (8, "Innovation and Advantages", "Narrative", "Done", "25", "26", "Assign reviewer"),
        (9, "Overview of EMR's Innovative Solutions", "Technical content", "Done", "7", "23", "Assign reviewer"),
        (10, "Advanced Algorithms and Machine Learning", "Narrative", "Done", "30", "28", "Assign reviewer"),
        (11, "Adaptive Communication Protocols", "Narrative", "Done", "9", "31", "Assign reviewer"),
        (12, "Advantages Over Current Technologies", "Narrative", "Done", "12", "0", "Assign reviewer"),
        (13, "Past Performance", "Narrative", "Done", "22", "33", "Assign reviewer"),
        (14, "Customer Feedback and Satisfaction Levels", "Narrative", "Done", "15", "34", "Assign reviewer"),
        (15, "Implementation Challenges and Solutions", "Narrative", "Done", "3", "35", "Assign reviewer"),
        (16, "Security Measures and Data Protection Policies", "Narrative", "In Process", "6", "36", "Assign reviewer"),
        (17, "Scalability and Future Proofing", "Narrative", "Done", "4", "37", "Assign reviewer"),
        (18, "Cost-Benefit Analysis", "Plain language", "Done", "14", "38", "Assign reviewer"),
        (19, "User Training and Onboarding Experience", "Narrative", "Done", "17", "39", "Assign reviewer"),
        (20, "Future Development Roadmap", "Narrative", "Done", "11", "40", "Assign reviewer"),
        (21, "System Architecture Overview", "Technical content", "In Process", "24", "18", "Maya Johnson"),
        (22, "Risk Management Plan", "Narrative", "Done", "15", "22", "Carlos Rodriguez"),
        (23, "Compliance Documentation", "Legal", "In Process", "31", "27", "Sarah Chen"),
        (24, "API Documentation", "Technical content", "Done", "8", "12", "Raj Patel"),
    ];

    raw.iter()
        .map(|&(id, header, section_type, status, target, limit, reviewer)| DocumentRow {
            id,
            header: header.to_string(),
            section_type: section_type.to_string(),
            status: status.to_string(),
            target: target.to_string(),
            limit: limit.to_string(),
            reviewer: reviewer.to_string(),
        })
        .collect()
}

fn visitor_chart_config() -> ChartConfig {
    ChartConfig::new()
        .with_series("mobile", "Mobile", "var(--chart-2)")
        .with_series("desktop", "Desktop", "var(--chart-1)")
}

fn visitor_chart_data(range: TimeRange) -> Vec<ChartDatum> {
    match range {
        TimeRange::Days90 => vec![
            ChartDatum::new("Apr 1").with_value("mobile", 150.0).with_value("desktop", 222.0),
            ChartDatum::new("Apr 8").with_value("mobile", 320.0).with_value("desktop", 409.0),
            ChartDatum::new("Apr 15").with_value("mobile", 170.0).with_value("desktop", 120.0),
            ChartDatum::new("Apr 22").with_value("mobile", 170.0).with_value("desktop", 224.0),
            ChartDatum::new("Apr 30").with_value("mobile", 380.0).with_value("desktop", 454.0),
            ChartDatum::new("May 7").with_value("mobile", 300.0).with_value("desktop", 388.0),
            ChartDatum::new("May 15").with_value("mobile", 380.0).with_value("desktop", 473.0),
            ChartDatum::new("May 22").with_value("mobile", 120.0).with_value("desktop", 81.0),
            ChartDatum::new("May 30").with_value("mobile", 280.0).with_value("desktop", 340.0),
            ChartDatum::new("Jun 7").with_value("mobile", 370.0).with_value("desktop", 323.0),
            ChartDatum::new("Jun 15").with_value("mobile", 350.0).with_value("desktop", 307.0),
            ChartDatum::new("Jun 22").with_value("mobile", 270.0).with_value("desktop", 317.0),
            ChartDatum::new("Jun 30").with_value("mobile", 400.0).with_value("desktop", 446.0),
        ],
        TimeRange::Days30 => vec![
            ChartDatum::new("Jun 1").with_value("mobile", 200.0).with_value("desktop", 178.0),
            ChartDatum::new("Jun 4").with_value("mobile", 380.0).with_value("desktop", 439.0),
            ChartDatum::new("Jun 7").with_value("mobile", 370.0).with_value("desktop", 323.0),
            ChartDatum::new("Jun 10").with_value("mobile", 200.0).with_value("desktop", 155.0),
            ChartDatum::new("Jun 14").with_value("mobile", 380.0).with_value("desktop", 426.0),
            ChartDatum::new("Jun 17").with_value("mobile", 520.0).with_value("desktop", 475.0),
            ChartDatum::new("Jun 20").with_value("mobile", 450.0).with_value("desktop", 408.0),
            ChartDatum::new("Jun 23").with_value("mobile", 530.0).with_value("desktop", 480.0),
            ChartDatum::new("Jun 27").with_value("mobile", 490.0).with_value("desktop", 448.0),
            ChartDatum::new("Jun 30").with_value("mobile", 400.0).with_value("desktop", 446.0),
        ],
        TimeRange::Days7 => vec![
            ChartDatum::new("Jun 24").with_value("mobile", 180.0).with_value("desktop", 132.0),
            ChartDatum::new("Jun 25").with_value("mobile", 190.0).with_value("desktop", 141.0),
            ChartDatum::new("Jun 26").with_value("mobile", 380.0).with_value("desktop", 434.0),
            ChartDatum::new("Jun 27").with_value("mobile", 490.0).with_value("desktop", 448.0),
            ChartDatum::new("Jun 28").with_value("mobile", 200.0).with_value("desktop", 149.0),
            ChartDatum::new("Jun 29").with_value("mobile", 160.0).with_value("desktop", 103.0),
            ChartDatum::new("Jun 30").with_value("mobile", 400.0).with_value("desktop", 446.0),
        ],
    }
}

fn drawer_chart_data() -> Vec<ChartDatum> {
    vec![
        ChartDatum::new("Jan").with_value("mobile", 80.0).with_value("desktop", 186.0),
        ChartDatum::new("Feb").with_value("mobile", 200.0).with_value("desktop", 305.0),
        ChartDatum::new("Mar").with_value("mobile", 120.0).with_value("desktop", 237.0),
        ChartDatum::new("Apr").with_value("mobile", 190.0).with_value("desktop", 73.0),
        ChartDatum::new("May").with_value("mobile", 130.0).with_value("desktop", 209.0),
        ChartDatum::new("Jun").with_value("mobile", 140.0).with_value("desktop", 214.0),
    ]
}

fn tab_label(tab: &str) -> &'static str {
    match tab {
        "past-performance" => "Past Performance",
        "key-personnel" => "Key Personnel",
        "focus-documents" => "Focus Documents",
        _ => "Outline",
    }
}

const NAV_MAIN_ITEMS: &[&str] = &["Dashboard", "Lifecycle", "Analytics", "Projects", "Team"];
const NAV_DOCUMENT_ITEMS: &[&str] = &["Data Library", "Reports", "Word Assistant"];
const NAV_SECONDARY_ITEMS: &[&str] = &["Settings", "Get Help", "Search"];
const SECTION_TYPES: &[&str] = &[
    "Cover page",
    "Table of contents",
    "Narrative",
    "Technical content",
    "Plain language",
    "Legal",
    "Focus Documents",
];
const REVIEWERS: &[&str] = &[
    "Eddie Lake",
    "Jamik Tashpulatov",
    "Emily Whalen",
    "Assign reviewer",
];

#[derive(Clone, Copy)]
struct DrawerState {
    open: Signal<bool>,
    row_id: Signal<Option<u32>>,
    header: Signal<String>,
    section_type: Signal<String>,
    status: Signal<String>,
    target: Signal<String>,
    limit: Signal<String>,
    reviewer: Signal<String>,
}

impl DrawerState {
    fn open_row(mut self, row: DocumentRow) {
        self.row_id.set(Some(row.id));
        self.header.set(row.header);
        self.section_type.set(row.section_type);
        self.status.set(row.status);
        self.target.set(row.target);
        self.limit.set(row.limit);
        self.reviewer.set(row.reviewer);
        self.open.set(true);
    }

    fn save_to(mut self, mut rows: Signal<Vec<DocumentRow>>) {
        if let Some(id) = (self.row_id)()
            && let Some(item) = rows.write().iter_mut().find(|r| r.id == id)
        {
            item.header = (self.header)();
            item.section_type = (self.section_type)();
            item.status = (self.status)();
            item.target = (self.target)();
            item.limit = (self.limit)();
            item.reviewer = (self.reviewer)();
        }
        self.open.set(false);
    }
}

fn add_new_section(
    mut rows: Signal<Vec<DocumentRow>>,
    mut next_id: Signal<u32>,
    mut page_index: Signal<usize>,
    drawer: DrawerState,
) {
    let id = next_id();
    next_id.set(id + 1);
    let new_row = DocumentRow {
        id,
        header: format!("New Section {id}"),
        section_type: "Narrative".to_string(),
        status: "In Process".to_string(),
        target: "10".to_string(),
        limit: "15".to_string(),
        reviewer: "Assign reviewer".to_string(),
    };
    rows.write().insert(0, new_row.clone());
    page_index.set(0);
    drawer.open_row(new_row);
}

/// Full-page v4 Dashboard example showcase rendered inside the `/examples` frame.
#[component]
pub fn DashboardExample() -> Element {
    let mut active_view = use_signal(|| "Documents".to_string());
    let mut time_range = use_signal(|| TimeRange::Days90);

    // Table state
    let mut rows = use_signal(seed_document_rows);
    let mut next_id = use_signal(|| 25_u32);
    let mut active_tab = use_signal(|| "outline".to_string());
    let mut selected_ids = use_signal(HashSet::<u32>::new);
    let mut favorite_ids = use_signal(HashSet::<u32>::new);
    let mut page_index = use_signal(|| 0_usize);
    let mut page_size = use_signal(|| 10_usize);

    // Column visibility state
    let mut show_type = use_signal(|| true);
    let mut show_status = use_signal(|| true);
    let mut show_target = use_signal(|| true);
    let mut show_limit = use_signal(|| true);
    let mut show_reviewer = use_signal(|| true);

    // Single table-level controlled Drawer state
    let mut drawer_open = use_signal(|| false);
    let drawer_row_id = use_signal(|| Option::<u32>::None);
    let mut draft_header = use_signal(String::new);
    let mut draft_type = use_signal(String::new);
    let mut draft_status = use_signal(String::new);
    let mut draft_target = use_signal(String::new);
    let mut draft_limit = use_signal(String::new);
    let mut draft_reviewer = use_signal(String::new);

    let drawer = DrawerState {
        open: drawer_open,
        row_id: drawer_row_id,
        header: draft_header,
        section_type: draft_type,
        status: draft_status,
        target: draft_target,
        limit: draft_limit,
        reviewer: draft_reviewer,
    };

    let current_view = active_view();
    let current_range = time_range();
    let chart_config = visitor_chart_config();
    let chart_data = visitor_chart_data(current_range);

    let all_rows = rows();
    let total_rows = all_rows.len();
    let current_page_size = page_size().max(1);
    let page_count = total_rows.div_ceil(current_page_size).max(1);
    let clamped_page = page_index().min(page_count - 1);
    let start_idx = clamped_page * current_page_size;
    let end_idx = (start_idx + current_page_size).min(total_rows);
    let page_rows: Vec<DocumentRow> = all_rows[start_idx..end_idx].to_vec();
    let page_row_ids: Vec<u32> = page_rows.iter().map(|r| r.id).collect();

    let selected_snapshot = selected_ids();
    let selected_total = selected_snapshot.len();
    let selected_on_page = page_row_ids
        .iter()
        .filter(|id| selected_snapshot.contains(id))
        .count();
    let header_checked = if !page_row_ids.is_empty() && selected_on_page == page_row_ids.len() {
        CheckedState::Checked
    } else if selected_on_page > 0 {
        CheckedState::Indeterminate
    } else {
        CheckedState::Unchecked
    };

    let visible_col_count = 3
        + usize::from(show_type())
        + usize::from(show_status())
        + usize::from(show_target())
        + usize::from(show_limit())
        + usize::from(show_reviewer());

    let drawer_chart_cfg = visitor_chart_config();
    let drawer_chart_pts = drawer_chart_data();

    rsx! {
        SidebarProvider {
            "data-example": "dashboard",
            class: "min-h-0 flex md:min-h-svh",
            style: "--sidebar-width: calc(var(--spacing) * 64); --header-height: calc(var(--spacing) * 12 + 1px);",

            // In-flow v4 AppSidebar
            Sidebar {
                variant: SidebarVariant::Sidebar,
                collapsible: SidebarCollapsible::None,
                class: "hidden h-auto shrink-0 border-r md:flex",

                SidebarHeader {
                    class: "border-b",
                    SidebarMenu {
                        SidebarMenuItem {
                            SidebarMenuButton {
                                class: "data-[slot=sidebar-menu-button]:p-1.5!",
                                onclick: move |_| active_view.set("Documents".to_string()),
                                BrandMarkIcon {}
                                span { class: "text-base font-semibold", "Acme Inc." }
                            }
                        }
                    }
                }

                SidebarContent {
                    // NavMain
                    SidebarGroup {
                        SidebarGroupContent {
                            SidebarGroupLabel { "Home" }
                            SidebarMenu {
                                for (idx, &item) in NAV_MAIN_ITEMS.iter().enumerate() {
                                    SidebarMenuItem {
                                        key: "{item}",
                                        SidebarMenuButton {
                                            tooltip: item,
                                            is_active: current_view == item,
                                            onclick: move |_| active_view.set(item.to_string()),
                                            MainNavIcon { index: idx }
                                            span { "{item}" }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // NavDocuments
                    SidebarGroup {
                        class: "group-data-[collapsible=icon]:hidden",
                        SidebarGroupLabel { "Documents" }
                        SidebarMenu {
                            for (idx, &doc_name) in NAV_DOCUMENT_ITEMS.iter().enumerate() {
                                SidebarMenuItem {
                                    key: "{doc_name}",
                                    SidebarMenuButton {
                                        has_action: true,
                                        is_active: current_view == doc_name,
                                        onclick: move |_| active_view.set(doc_name.to_string()),
                                        DocNavIcon { index: idx }
                                        span { "{doc_name}" }
                                    }
                                    DropdownMenu {
                                        DropdownMenuTrigger {
                                            child: Some(Callback::new(move |attrs: Vec<Attribute>| {
                                                rsx! {
                                                    SidebarMenuAction {
                                                        show_on_hover: true,
                                                        class: "rounded-sm data-[state=open]:bg-accent",
                                                        attributes: attrs,
                                                        MoreHorizontal { class: "size-4" }
                                                        span { class: "sr-only", "More" }
                                                    }
                                                }
                                            })),
                                        }
                                        DropdownMenuContent {
                                            class: "w-24 rounded-lg",
                                            side: Some(DropdownMenuSide::Right),
                                            align: DropdownMenuAlign::Start,
                                            DropdownMenuItem {
                                                on_select: move |_| active_view.set(doc_name.to_string()),
                                                FolderIcon {}
                                                span { "Open" }
                                            }
                                            DropdownMenuItem {
                                                ShareIcon {}
                                                span { "Share" }
                                            }
                                            DropdownMenuSeparator {}
                                            DropdownMenuItem {
                                                variant: DropdownMenuItemVariant::Destructive,
                                                TrashIcon {}
                                                span { "Delete" }
                                            }
                                        }
                                    }
                                }
                            }
                            SidebarMenuItem {
                                SidebarMenuButton {
                                    class: "text-sidebar-foreground/70",
                                    onclick: move |_| active_view.set("Documents".to_string()),
                                    MoreHorizontal { class: "text-sidebar-foreground/70" }
                                    span { "More" }
                                }
                            }
                        }
                    }

                    // NavSecondary
                    SidebarGroup {
                        class: "mt-auto",
                        SidebarGroupContent {
                            SidebarMenu {
                                for (idx, &sec) in NAV_SECONDARY_ITEMS.iter().enumerate() {
                                    SidebarMenuItem {
                                        key: "{sec}",
                                        SidebarMenuButton {
                                            is_active: current_view == sec,
                                            onclick: move |_| active_view.set(sec.to_string()),
                                            SecondaryNavIcon { index: idx }
                                            span { "{sec}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // NavUser
                SidebarFooter {
                    SidebarMenu {
                        SidebarMenuItem {
                            DropdownMenu {
                                DropdownMenuTrigger {
                                    child: Some(Callback::new(move |attrs: Vec<Attribute>| {
                                        rsx! {
                                            SidebarMenuButton {
                                                size: SidebarMenuButtonSize::Lg,
                                                class: "data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground",
                                                attributes: attrs,
                                                Avatar {
                                                    class: "h-8 w-8 rounded-lg grayscale",
                                                    AvatarFallback { class: "rounded-lg", "CN" }
                                                }
                                                div { class: "grid flex-1 text-left text-sm leading-tight",
                                                    span { class: "truncate font-medium", "shadcn" }
                                                    span { class: "truncate text-xs text-muted-foreground", "m@example.com" }
                                                }
                                                EllipsisVerticalIcon { class: "ml-auto size-4" }
                                            }
                                        }
                                    })),
                                }
                                DropdownMenuContent {
                                    class: "w-(--radix-dropdown-menu-trigger-width) min-w-56 rounded-lg",
                                    side: Some(DropdownMenuSide::Right),
                                    align: DropdownMenuAlign::End,
                                    side_offset: 4.0,
                                    DropdownMenuLabel {
                                        class: "p-0 font-normal",
                                        div { class: "flex items-center gap-2 px-1 py-1.5 text-left text-sm",
                                            Avatar {
                                                class: "h-8 w-8 rounded-lg",
                                                AvatarFallback { class: "rounded-lg", "CN" }
                                            }
                                            div { class: "grid flex-1 text-left text-sm leading-tight",
                                                span { class: "truncate font-medium", "shadcn" }
                                                span { class: "truncate text-xs text-muted-foreground", "m@example.com" }
                                            }
                                        }
                                    }
                                    DropdownMenuSeparator {}
                                    DropdownMenuGroup {
                                        DropdownMenuItem {
                                            UserCircleIcon {}
                                            "Account"
                                        }
                                        DropdownMenuItem {
                                            CreditCardIcon {}
                                            "Billing"
                                        }
                                        DropdownMenuItem {
                                            BellIcon {}
                                            "Notifications"
                                        }
                                    }
                                    DropdownMenuSeparator {}
                                    DropdownMenuItem {
                                        LogOutIcon {}
                                        "Log out"
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Main content inset
            SidebarInset {
                class: "min-w-0",

                // SiteHeader
                header {
                    class: "sticky top-0 z-10 flex h-(--header-height) shrink-0 items-center gap-2 border-b bg-background/90 transition-[width,height] ease-linear group-has-data-[collapsible=icon]/sidebar-wrapper:h-(--header-height)",
                    div {
                        class: "flex w-full items-center gap-1 px-4 lg:gap-2 lg:px-6",
                        h1 { class: "text-base font-medium", "{current_view}" }
                        div {
                            class: "ml-auto flex items-center gap-2",
                            Button {
                                size: ButtonSize::Sm,
                                class: "hidden h-7 sm:flex",
                                on_click: move |_| add_new_section(rows, next_id, page_index, drawer),
                                CirclePlusIcon {}
                                span { "Quick Create" }
                            }
                        }
                    }
                }

                // Body
                div {
                    class: "flex flex-1 flex-col",
                    div {
                        class: "@container/main flex flex-1 flex-col gap-2",
                        div {
                            class: "flex flex-col gap-4 py-4 md:gap-6 md:py-6",

                            // SectionCards
                            div {
                                class: "grid grid-cols-1 gap-4 px-4 *:data-[slot=card]:bg-gradient-to-t *:data-[slot=card]:from-primary/5 *:data-[slot=card]:to-card *:data-[slot=card]:shadow-xs lg:px-6 @xl/main:grid-cols-2 @5xl/main:grid-cols-4",

                                KpiCard {
                                    description: "Total Revenue",
                                    value: "$1,250.00",
                                    badge_text: "+12.5%",
                                    trending_up: true,
                                    headline: "Trending up this month",
                                    subtext: "Visitors for the last 6 months",
                                }
                                KpiCard {
                                    description: "New Customers",
                                    value: "1,234",
                                    badge_text: "-20%",
                                    trending_up: false,
                                    headline: "Down 20% this period",
                                    subtext: "Acquisition needs attention",
                                }
                                KpiCard {
                                    description: "Active Accounts",
                                    value: "45,678",
                                    badge_text: "+12.5%",
                                    trending_up: true,
                                    headline: "Strong user retention",
                                    subtext: "Engagement exceed targets",
                                }
                                KpiCard {
                                    description: "Growth Rate",
                                    value: "4.5%",
                                    badge_text: "+4.5%",
                                    trending_up: true,
                                    headline: "Steady performance increase",
                                    subtext: "Meets growth projections",
                                }
                            }

                            // ChartAreaInteractive
                            div {
                                class: "px-4 lg:px-6",
                                Card {
                                    class: "@container/card",
                                    CardHeader {
                                        has_action: true,
                                        has_description: true,
                                        CardTitle { "Total Visitors" }
                                        CardDescription {
                                            span { class: "hidden @[540px]/card:block", "Total for the last 3 months" }
                                            span { class: "@[540px]/card:hidden", "Last 3 months" }
                                        }
                                        CardAction {
                                            ToggleGroup {
                                                spacing: 0,
                                                r#type: ToggleGroupMode::Single,
                                                variant: Some(ToggleVariant::Outline),
                                                value: Some(current_range.as_str().to_string()),
                                                on_value_change: move |v: String| {
                                                    if let Some(next) = TimeRange::from_str(&v) {
                                                        time_range.set(next);
                                                    }
                                                },
                                                class: "hidden *:data-[slot=toggle-group-item]:px-4! @[767px]/card:flex",
                                                ToggleGroupItem { value: "90d", "Last 3 months" }
                                                ToggleGroupItem { value: "30d", "Last 30 days" }
                                                ToggleGroupItem { value: "7d", "Last 7 days" }
                                            }
                                            Select {
                                                value: Some(current_range.as_str().to_string()),
                                                on_value_change: move |v: Option<String>| {
                                                    if let Some(next) = v.as_deref().and_then(TimeRange::from_str) {
                                                        time_range.set(next);
                                                    }
                                                },
                                                SelectTrigger {
                                                    class: "flex w-40 **:data-[slot=select-value]:block **:data-[slot=select-value]:truncate @[767px]/card:hidden",
                                                    size: SelectTriggerSize::Sm,
                                                    "aria-label": "Select a value",
                                                    SelectValue {
                                                        placeholder: "Last 3 months",
                                                        "{current_range.label()}"
                                                    }
                                                }
                                                SelectContent {
                                                    position: SelectPosition::Popper,
                                                    class: "rounded-xl",
                                                    SelectItem { value: "90d", class: "rounded-lg", "Last 3 months" }
                                                    SelectItem { value: "30d", class: "rounded-lg", "Last 30 days" }
                                                    SelectItem { value: "7d", class: "rounded-lg", "Last 7 days" }
                                                }
                                            }
                                        }
                                    }
                                    CardContent {
                                        class: "px-2 pt-4 sm:px-6 sm:pt-6",
                                        ChartContainer {
                                            id: "example-dashboard-visitors",
                                            config: chart_config,
                                            data: chart_data.clone(),
                                            class: "aspect-auto h-[250px] w-full",
                                            AreaChart {
                                                data: chart_data,
                                                series: vec!["mobile".to_string(), "desktop".to_string()],
                                                stacked: true,
                                                smooth: true,
                                                show_y_axis: false,
                                                fill_opacity: 0.35,
                                            }
                                            ChartTooltip {
                                                indicator: ChartTooltipIndicator::Dot,
                                            }
                                        }
                                    }
                                }
                            }

                            // Interactive v4 Table + Tabs
                            Tabs {
                                value: Some(active_tab()),
                                on_value_change: move |v: String| active_tab.set(v),
                                class: "w-full flex-col justify-start gap-6",

                                div {
                                    class: "flex items-center justify-between px-4 lg:px-6",
                                    Label {
                                        r#for: "view-selector",
                                        class: "sr-only",
                                        "View"
                                    }
                                    Select {
                                        value: Some(active_tab()),
                                        on_value_change: move |v: Option<String>| {
                                            if let Some(next) = v {
                                                active_tab.set(next);
                                            }
                                        },
                                        SelectTrigger {
                                            class: "flex w-fit @4xl/main:hidden",
                                            size: SelectTriggerSize::Sm,
                                            id: "view-selector",
                                            SelectValue {
                                                placeholder: "Select a view",
                                                "{tab_label(&active_tab())}"
                                            }
                                        }
                                        SelectContent {
                                            position: SelectPosition::Popper,
                                            SelectItem { value: "outline", "Outline" }
                                            SelectItem { value: "past-performance", "Past Performance" }
                                            SelectItem { value: "key-personnel", "Key Personnel" }
                                            SelectItem { value: "focus-documents", "Focus Documents" }
                                        }
                                    }
                                    TabsList {
                                        class: "hidden **:data-[slot=badge]:size-5 **:data-[slot=badge]:rounded-full **:data-[slot=badge]:bg-muted-foreground/30 **:data-[slot=badge]:px-1 @4xl/main:flex",
                                        TabsTrigger { value: "outline", "Outline" }
                                        TabsTrigger {
                                            value: "past-performance",
                                            "Past Performance "
                                            Badge { variant: BadgeVariant::Secondary, "3" }
                                        }
                                        TabsTrigger {
                                            value: "key-personnel",
                                            "Key Personnel "
                                            Badge { variant: BadgeVariant::Secondary, "2" }
                                        }
                                        TabsTrigger { value: "focus-documents", "Focus Documents" }
                                    }
                                    div {
                                        class: "flex items-center gap-2",
                                        DropdownMenu {
                                            DropdownMenuTrigger {
                                                child: Some(Callback::new(move |attrs: Vec<Attribute>| {
                                                    rsx! {
                                                        Button {
                                                            variant: ButtonVariant::Outline,
                                                            size: ButtonSize::Sm,
                                                            attributes: attrs,
                                                            ColumnsIcon {}
                                                            span { class: "hidden lg:inline", "Customize Columns" }
                                                            span { class: "lg:hidden", "Columns" }
                                                            ChevronDown { class: "size-4" }
                                                        }
                                                    }
                                                })),
                                            }
                                            DropdownMenuContent {
                                                align: DropdownMenuAlign::End,
                                                class: "w-56",
                                                DropdownMenuCheckboxItem {
                                                    class: "capitalize",
                                                    close_on_select: false,
                                                    checked: Some(if show_type() { CheckedState::Checked } else { CheckedState::Unchecked }),
                                                    on_checked_change: move |s: CheckedState| show_type.set(s.is_checked()),
                                                    "type"
                                                }
                                                DropdownMenuCheckboxItem {
                                                    class: "capitalize",
                                                    close_on_select: false,
                                                    checked: Some(if show_status() { CheckedState::Checked } else { CheckedState::Unchecked }),
                                                    on_checked_change: move |s: CheckedState| show_status.set(s.is_checked()),
                                                    "status"
                                                }
                                                DropdownMenuCheckboxItem {
                                                    class: "capitalize",
                                                    close_on_select: false,
                                                    checked: Some(if show_target() { CheckedState::Checked } else { CheckedState::Unchecked }),
                                                    on_checked_change: move |s: CheckedState| show_target.set(s.is_checked()),
                                                    "target"
                                                }
                                                DropdownMenuCheckboxItem {
                                                    class: "capitalize",
                                                    close_on_select: false,
                                                    checked: Some(if show_limit() { CheckedState::Checked } else { CheckedState::Unchecked }),
                                                    on_checked_change: move |s: CheckedState| show_limit.set(s.is_checked()),
                                                    "limit"
                                                }
                                                DropdownMenuCheckboxItem {
                                                    class: "capitalize",
                                                    close_on_select: false,
                                                    checked: Some(if show_reviewer() { CheckedState::Checked } else { CheckedState::Unchecked }),
                                                    on_checked_change: move |s: CheckedState| show_reviewer.set(s.is_checked()),
                                                    "reviewer"
                                                }
                                            }
                                        }
                                        Button {
                                            variant: ButtonVariant::Outline,
                                            size: ButtonSize::Sm,
                                            on_click: move |_| add_new_section(rows, next_id, page_index, drawer),
                                            PlusIcon {}
                                            span { class: "hidden lg:inline", "Add Section" }
                                        }
                                    }
                                }

                                TabsContent {
                                    value: "outline",
                                    class: "relative flex flex-col gap-4 overflow-auto px-4 lg:px-6",
                                    div {
                                        class: "overflow-hidden rounded-lg border",
                                        Table {
                                            TableHeader {
                                                class: "sticky top-0 z-10 bg-muted",
                                                TableRow {
                                                    TableHead {
                                                        has_checkbox: true,
                                                        div {
                                                            class: "flex items-center justify-center",
                                                            Checkbox {
                                                                checked: Some(header_checked),
                                                                on_checked_change: move |state: CheckedState| {
                                                                    let mut set = selected_ids.write();
                                                                    if state.is_checked() {
                                                                        for id in &page_row_ids {
                                                                            set.insert(*id);
                                                                        }
                                                                    } else {
                                                                        for id in &page_row_ids {
                                                                            set.remove(id);
                                                                        }
                                                                    }
                                                                },
                                                                "aria-label": "Select all",
                                                            }
                                                        }
                                                    }
                                                    TableHead { "Header" }
                                                    if show_type() {
                                                        TableHead { "Section Type" }
                                                    }
                                                    if show_status() {
                                                        TableHead { "Status" }
                                                    }
                                                    if show_target() {
                                                        TableHead {
                                                            div { class: "w-full text-right", "Target" }
                                                        }
                                                    }
                                                    if show_limit() {
                                                        TableHead {
                                                            div { class: "w-full text-right", "Limit" }
                                                        }
                                                    }
                                                    if show_reviewer() {
                                                        TableHead { "Reviewer" }
                                                    }
                                                    TableHead {}
                                                }
                                            }
                                            TableBody {
                                                class: "**:data-[slot=table-cell]:first:w-8",
                                                if page_rows.is_empty() {
                                                    TableRow {
                                                        TableCell {
                                                            colspan: "{visible_col_count}",
                                                            class: "h-24 text-center",
                                                            "No results."
                                                        }
                                                    }
                                                } else {
                                                    for row in page_rows {
                                                        {
                                                            let row_id = row.id;
                                                            let row_for_link = row.clone();
                                                            let row_for_edit = row.clone();
                                                            let row_for_copy = row.clone();
                                                            let is_selected = selected_snapshot.contains(&row_id);
                                                            let is_favorite = favorite_ids.read().contains(&row_id);
                                                            let is_done = row.status == "Done";
                                                            let is_assigned = row.reviewer != "Assign reviewer";
                                                            let target_id = format!("{row_id}-target");
                                                            let limit_id = format!("{row_id}-limit");
                                                            let reviewer_id = format!("{row_id}-reviewer");

                                                            rsx! {
                                                                TableRow {
                                                                    key: "{row_id}",
                                                                    "data-state": if is_selected { "selected" } else { "" },

                                                                    TableCell {
                                                                        has_checkbox: true,
                                                                        div {
                                                                            class: "flex items-center justify-center",
                                                                            Checkbox {
                                                                                checked: Some(if is_selected {
                                                                                    CheckedState::Checked
                                                                                } else {
                                                                                    CheckedState::Unchecked
                                                                                }),
                                                                                on_checked_change: move |state: CheckedState| {
                                                                                    let mut set = selected_ids.write();
                                                                                    if state.is_checked() {
                                                                                        set.insert(row_id);
                                                                                    } else {
                                                                                        set.remove(&row_id);
                                                                                    }
                                                                                },
                                                                                "aria-label": "Select row",
                                                                            }
                                                                        }
                                                                    }

                                                                    TableCell {
                                                                        Button {
                                                                            variant: ButtonVariant::Link,
                                                                            class: "w-fit px-0 text-left text-foreground",
                                                                            on_click: move |_| drawer.open_row(row_for_link.clone()),
                                                                            "{row.header}"
                                                                        }
                                                                    }

                                                                    if show_type() {
                                                                        TableCell {
                                                                            div {
                                                                                class: "w-32",
                                                                                Badge {
                                                                                    variant: BadgeVariant::Outline,
                                                                                    class: "px-1.5 text-muted-foreground",
                                                                                    "{row.section_type}"
                                                                                }
                                                                            }
                                                                        }
                                                                    }

                                                                    if show_status() {
                                                                        TableCell {
                                                                            Badge {
                                                                                variant: BadgeVariant::Outline,
                                                                                class: "gap-1 px-1.5 text-muted-foreground",
                                                                                if is_done {
                                                                                    CircleCheck { class: "size-3.5 text-emerald-500 dark:text-emerald-400" }
                                                                                } else {
                                                                                    Loader2 { class: "size-3.5" }
                                                                                }
                                                                                "{row.status}"
                                                                            }
                                                                        }
                                                                    }

                                                                    if show_target() {
                                                                        TableCell {
                                                                            form {
                                                                                onsubmit: move |evt| evt.prevent_default(),
                                                                                Label {
                                                                                    r#for: target_id.clone(),
                                                                                    class: "sr-only",
                                                                                    "Target"
                                                                                }
                                                                                Input {
                                                                                    id: target_id,
                                                                                    class: "h-8 w-16 border-transparent bg-transparent text-right shadow-none hover:bg-input/30 focus-visible:border focus-visible:bg-background dark:bg-transparent dark:hover:bg-input/30 dark:focus-visible:bg-input/30",
                                                                                    value: "{row.target}",
                                                                                    oninput: move |evt: FormEvent| {
                                                                                        let next_val = evt.value();
                                                                                        if let Some(item) = rows.write().iter_mut().find(|r| r.id == row_id) {
                                                                                            item.target = next_val;
                                                                                        }
                                                                                    },
                                                                                }
                                                                            }
                                                                        }
                                                                    }

                                                                    if show_limit() {
                                                                        TableCell {
                                                                            form {
                                                                                onsubmit: move |evt| evt.prevent_default(),
                                                                                Label {
                                                                                    r#for: limit_id.clone(),
                                                                                    class: "sr-only",
                                                                                    "Limit"
                                                                                }
                                                                                Input {
                                                                                    id: limit_id,
                                                                                    class: "h-8 w-16 border-transparent bg-transparent text-right shadow-none hover:bg-input/30 focus-visible:border focus-visible:bg-background dark:bg-transparent dark:hover:bg-input/30 dark:focus-visible:bg-input/30",
                                                                                    value: "{row.limit}",
                                                                                    oninput: move |evt: FormEvent| {
                                                                                        let next_val = evt.value();
                                                                                        if let Some(item) = rows.write().iter_mut().find(|r| r.id == row_id) {
                                                                                            item.limit = next_val;
                                                                                        }
                                                                                    },
                                                                                }
                                                                            }
                                                                        }
                                                                    }

                                                                    if show_reviewer() {
                                                                        TableCell {
                                                                            if is_assigned {
                                                                                "{row.reviewer}"
                                                                            } else {
                                                                                Label {
                                                                                    r#for: reviewer_id.clone(),
                                                                                    class: "sr-only",
                                                                                    "Reviewer"
                                                                                }
                                                                                Select {
                                                                                    on_value_change: move |v: Option<String>| {
                                                                                        if let Some(reviewer) = v
                                                                                            && let Some(item) = rows.write().iter_mut().find(|r| r.id == row_id)
                                                                                        {
                                                                                            item.reviewer = reviewer;
                                                                                        }
                                                                                    },
                                                                                    SelectTrigger {
                                                                                        class: "w-38 **:data-[slot=select-value]:block **:data-[slot=select-value]:truncate",
                                                                                        size: SelectTriggerSize::Sm,
                                                                                        id: reviewer_id,
                                                                                        SelectValue { placeholder: "Assign reviewer" }
                                                                                    }
                                                                                    SelectContent {
                                                                                        align: SelectAlign::End,
                                                                                        position: SelectPosition::Popper,
                                                                                        SelectItem { value: "Eddie Lake", "Eddie Lake" }
                                                                                        SelectItem { value: "Jamik Tashpulatov", "Jamik Tashpulatov" }
                                                                                        SelectItem { value: "Emily Whalen", "Emily Whalen" }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }

                                                                    TableCell {
                                                                        DropdownMenu {
                                                                            DropdownMenuTrigger {
                                                                                child: Some(Callback::new(move |attrs: Vec<Attribute>| {
                                                                                    rsx! {
                                                                                        Button {
                                                                                            variant: ButtonVariant::Ghost,
                                                                                            size: ButtonSize::Icon,
                                                                                            class: "flex size-8 text-muted-foreground data-[state=open]:bg-muted",
                                                                                            attributes: attrs,
                                                                                            EllipsisVerticalIcon { class: "size-4" }
                                                                                            span { class: "sr-only", "Open menu" }
                                                                                        }
                                                                                    }
                                                                                })),
                                                                            }
                                                                            DropdownMenuContent {
                                                                                align: DropdownMenuAlign::End,
                                                                                class: "w-32",
                                                                                DropdownMenuItem {
                                                                                    on_select: move |_| drawer.open_row(row_for_edit.clone()),
                                                                                    "Edit"
                                                                                }
                                                                                DropdownMenuItem {
                                                                                    on_select: move |_| {
                                                                                        let new_id = next_id();
                                                                                        next_id.set(new_id + 1);
                                                                                        let mut copy = row_for_copy.clone();
                                                                                        copy.id = new_id;
                                                                                        copy.header = format!("{} (Copy)", copy.header);
                                                                                        let mut list = rows.write();
                                                                                        if let Some(pos) = list.iter().position(|r| r.id == row_id) {
                                                                                            list.insert(pos + 1, copy);
                                                                                        } else {
                                                                                            list.push(copy);
                                                                                        }
                                                                                    },
                                                                                    "Make a copy"
                                                                                }
                                                                                DropdownMenuItem {
                                                                                    on_select: move |_| {
                                                                                        let mut favs = favorite_ids.write();
                                                                                        if !favs.remove(&row_id) {
                                                                                            favs.insert(row_id);
                                                                                        }
                                                                                    },
                                                                                    if is_favorite { "Unfavorite" } else { "Favorite" }
                                                                                }
                                                                                DropdownMenuSeparator {}
                                                                                DropdownMenuItem {
                                                                                    variant: DropdownMenuItemVariant::Destructive,
                                                                                    on_select: move |_| {
                                                                                        rows.write().retain(|r| r.id != row_id);
                                                                                        selected_ids.write().remove(&row_id);
                                                                                        favorite_ids.write().remove(&row_id);
                                                                                    },
                                                                                    "Delete"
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

                                    // Pagination bar
                                    div {
                                        class: "flex items-center justify-between px-4",
                                        div {
                                            class: "hidden flex-1 text-sm text-muted-foreground lg:flex",
                                            "{selected_total} of {total_rows} row(s) selected."
                                        }
                                        div {
                                            class: "flex w-full items-center gap-8 lg:w-fit",
                                            div {
                                                class: "hidden items-center gap-2 lg:flex",
                                                Label {
                                                    r#for: "rows-per-page",
                                                    class: "text-sm font-medium",
                                                    "Rows per page"
                                                }
                                                Select {
                                                    value: Some(current_page_size.to_string()),
                                                    on_value_change: move |v: Option<String>| {
                                                        if let Some(sz) = v.and_then(|s| s.parse::<usize>().ok()) {
                                                            page_size.set(sz);
                                                            page_index.set(0);
                                                        }
                                                    },
                                                    SelectTrigger {
                                                        size: SelectTriggerSize::Sm,
                                                        class: "w-20",
                                                        id: "rows-per-page",
                                                        SelectValue {
                                                            placeholder: "{current_page_size}",
                                                            "{current_page_size}"
                                                        }
                                                    }
                                                    SelectContent {
                                                        side: SelectSide::Top,
                                                        position: SelectPosition::Popper,
                                                        for sz in [10_usize, 20, 30, 40, 50] {
                                                            SelectItem {
                                                                key: "{sz}",
                                                                value: "{sz}",
                                                                "{sz}"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            div {
                                                class: "flex w-fit items-center justify-center text-sm font-medium",
                                                "Page {clamped_page + 1} of {page_count}"
                                            }
                                            div {
                                                class: "ml-auto flex items-center gap-2 lg:ml-0",
                                                Button {
                                                    variant: ButtonVariant::Outline,
                                                    size: ButtonSize::Icon,
                                                    class: "hidden h-8 w-8 p-0 lg:flex",
                                                    disabled: clamped_page == 0,
                                                    on_click: move |_| page_index.set(0),
                                                    span { class: "sr-only", "Go to first page" }
                                                    ChevronsLeftIcon {}
                                                }
                                                Button {
                                                    variant: ButtonVariant::Outline,
                                                    size: ButtonSize::Icon,
                                                    class: "size-8",
                                                    disabled: clamped_page == 0,
                                                    on_click: move |_| page_index.set(clamped_page.saturating_sub(1)),
                                                    span { class: "sr-only", "Go to previous page" }
                                                    ChevronLeft { class: "size-4" }
                                                }
                                                Button {
                                                    variant: ButtonVariant::Outline,
                                                    size: ButtonSize::Icon,
                                                    class: "size-8",
                                                    disabled: clamped_page + 1 >= page_count,
                                                    on_click: move |_| {
                                                        if clamped_page + 1 < page_count {
                                                            page_index.set(clamped_page + 1);
                                                        }
                                                    },
                                                    span { class: "sr-only", "Go to next page" }
                                                    ChevronRight { class: "size-4" }
                                                }
                                                Button {
                                                    variant: ButtonVariant::Outline,
                                                    size: ButtonSize::Icon,
                                                    class: "hidden size-8 lg:flex",
                                                    disabled: clamped_page + 1 >= page_count,
                                                    on_click: move |_| page_index.set(page_count.saturating_sub(1)),
                                                    span { class: "sr-only", "Go to last page" }
                                                    ChevronsRightIcon {}
                                                }
                                            }
                                        }
                                    }
                                }

                                TabsContent {
                                    value: "past-performance",
                                    class: "flex flex-col px-4 lg:px-6",
                                    div { class: "aspect-video w-full flex-1 rounded-lg border border-dashed" }
                                }
                                TabsContent {
                                    value: "key-personnel",
                                    class: "flex flex-col px-4 lg:px-6",
                                    div { class: "aspect-video w-full flex-1 rounded-lg border border-dashed" }
                                }
                                TabsContent {
                                    value: "focus-documents",
                                    class: "flex flex-col px-4 lg:px-6",
                                    div { class: "aspect-video w-full flex-1 rounded-lg border border-dashed" }
                                }
                            }
                        }
                    }
                }
            }

            // Single table-level controlled right Drawer detail viewer
            Drawer {
                open: Some(drawer_open()),
                on_open_change: move |open: bool| drawer_open.set(open),
                direction: DrawerDirection::Right,
                DrawerContent {
                    DrawerHeader {
                        class: "gap-1",
                        DrawerTitle { "{draft_header}" }
                        DrawerDescription { "Showing total visitors for the last 6 months" }
                    }
                    div {
                        class: "flex flex-col gap-4 overflow-y-auto px-4 text-sm",
                        ChartContainer {
                            id: "example-dashboard-drawer-chart",
                            config: drawer_chart_cfg,
                            data: drawer_chart_pts.clone(),
                            class: "aspect-auto h-[180px] w-full",
                            AreaChart {
                                data: drawer_chart_pts,
                                series: vec!["mobile".to_string(), "desktop".to_string()],
                                stacked: true,
                                smooth: true,
                                show_x_axis: false,
                                show_y_axis: false,
                                fill_opacity: 0.45,
                            }
                            ChartTooltip {
                                indicator: ChartTooltipIndicator::Dot,
                            }
                        }
                        Separator {}
                        div {
                            class: "grid gap-2",
                            div {
                                class: "flex items-center gap-2 leading-none font-medium",
                                "Trending up by 5.2% this month "
                                TrendIcon { up: true, class: "size-4" }
                            }
                            div {
                                class: "text-muted-foreground",
                                "Showing total visitors for the last 6 months. This is just some random text to test the layout. It spans multiple lines and should wrap around."
                            }
                        }
                        Separator {}
                        form {
                            class: "flex flex-col gap-4",
                            onsubmit: move |evt| {
                                evt.prevent_default();
                                drawer.save_to(rows);
                            },
                            div {
                                class: "flex flex-col gap-3",
                                Label { r#for: "drawer-header", "Header" }
                                Input {
                                    id: "drawer-header",
                                    value: "{draft_header}",
                                    oninput: move |evt: FormEvent| draft_header.set(evt.value()),
                                }
                            }
                            div {
                                class: "grid grid-cols-2 gap-4",
                                div {
                                    class: "flex flex-col gap-3",
                                    Label { r#for: "drawer-type", "Type" }
                                    Select {
                                        value: Some(draft_type()),
                                        on_value_change: move |v: Option<String>| {
                                            if let Some(next) = v {
                                                draft_type.set(next);
                                            }
                                        },
                                        SelectTrigger {
                                            id: "drawer-type",
                                            class: "w-full",
                                            SelectValue {
                                                placeholder: "Select a type",
                                                "{draft_type}"
                                            }
                                        }
                                        SelectContent {
                                            position: SelectPosition::Popper,
                                            for &kind in SECTION_TYPES {
                                                SelectItem { key: "{kind}", value: "{kind}", "{kind}" }
                                            }
                                        }
                                    }
                                }
                                div {
                                    class: "flex flex-col gap-3",
                                    Label { r#for: "drawer-status", "Status" }
                                    Select {
                                        value: Some(draft_status()),
                                        on_value_change: move |v: Option<String>| {
                                            if let Some(next) = v {
                                                draft_status.set(next);
                                            }
                                        },
                                        SelectTrigger {
                                            id: "drawer-status",
                                            class: "w-full",
                                            SelectValue {
                                                placeholder: "Select a status",
                                                "{draft_status}"
                                            }
                                        }
                                        SelectContent {
                                            position: SelectPosition::Popper,
                                            SelectItem { value: "Done", "Done" }
                                            SelectItem { value: "In Process", "In Process" }
                                            SelectItem { value: "Not Started", "Not Started" }
                                        }
                                    }
                                }
                            }
                            div {
                                class: "grid grid-cols-2 gap-4",
                                div {
                                    class: "flex flex-col gap-3",
                                    Label { r#for: "drawer-target", "Target" }
                                    Input {
                                        id: "drawer-target",
                                        value: "{draft_target}",
                                        oninput: move |evt: FormEvent| draft_target.set(evt.value()),
                                    }
                                }
                                div {
                                    class: "flex flex-col gap-3",
                                    Label { r#for: "drawer-limit", "Limit" }
                                    Input {
                                        id: "drawer-limit",
                                        value: "{draft_limit}",
                                        oninput: move |evt: FormEvent| draft_limit.set(evt.value()),
                                    }
                                }
                            }
                            div {
                                class: "flex flex-col gap-3",
                                Label { r#for: "drawer-reviewer", "Reviewer" }
                                Select {
                                    value: Some(draft_reviewer()),
                                    on_value_change: move |v: Option<String>| {
                                        if let Some(next) = v {
                                            draft_reviewer.set(next);
                                        }
                                    },
                                    SelectTrigger {
                                        id: "drawer-reviewer",
                                        class: "w-full",
                                        SelectValue {
                                            placeholder: "Select a reviewer",
                                            "{draft_reviewer}"
                                        }
                                    }
                                    SelectContent {
                                        position: SelectPosition::Popper,
                                        for &rev in REVIEWERS {
                                            SelectItem { key: "{rev}", value: "{rev}", "{rev}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    DrawerFooter {
                        Button {
                            on_click: move |_| drawer.save_to(rows),
                            "Submit"
                        }
                        DrawerClose {
                            child: Some(Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        attributes: attrs,
                                        "Done"
                                    }
                                }
                            })),
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn KpiCard(
    description: &'static str,
    value: &'static str,
    badge_text: &'static str,
    trending_up: bool,
    headline: &'static str,
    subtext: &'static str,
) -> Element {
    rsx! {
        Card {
            class: "@container/card",
            has_footer: true,
            CardHeader {
                has_action: true,
                has_description: true,
                CardDescription { "{description}" }
                CardTitle {
                    class: "text-2xl font-semibold tabular-nums @[250px]/card:text-3xl",
                    "{value}"
                }
                CardAction {
                    Badge {
                        variant: BadgeVariant::Outline,
                        TrendIcon { up: trending_up, class: "size-3.5" }
                        "{badge_text}"
                    }
                }
            }
            CardFooter {
                class: "flex-col items-start gap-1.5 text-sm",
                div {
                    class: "line-clamp-1 flex items-center gap-2 font-medium",
                    "{headline} "
                    TrendIcon { up: trending_up, class: "size-4" }
                }
                div {
                    class: "text-muted-foreground",
                    "{subtext}"
                }
            }
        }
    }
}

#[component]
fn BrandMarkIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: "size-5! shrink-0",
            path { d: "M5.636 5.636a9 9 0 1 0 12.728 12.728a9 9 0 0 0 -12.728 -12.728z" }
            path { d: "M16.243 7.757a6 6 0 0 0 -8.486 0" }
        }
    }
}

#[component]
fn MainNavIcon(index: usize) -> Element {
    match index {
        0 => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-4 shrink-0",
                rect { width: "7", height: "9", x: "3", y: "3", rx: "1" }
                rect { width: "7", height: "5", x: "14", y: "3", rx: "1" }
                rect { width: "7", height: "9", x: "14", y: "12", rx: "1" }
                rect { width: "7", height: "5", x: "3", y: "16", rx: "1" }
            }
        },
        1 => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-4 shrink-0",
                path { d: "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" }
                path { d: "M3 3v5h5" }
            }
        },
        2 => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-4 shrink-0",
                path { d: "M3 3v16a2 2 0 0 0 2 2h16" }
                path { d: "M18 17V9" }
                path { d: "M13 17V5" }
                path { d: "M8 17v-3" }
            }
        },
        3 => rsx! {
            FolderIcon {}
        },
        _ => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-4 shrink-0",
                path { d: "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" }
                circle { cx: "9", cy: "7", r: "4" }
                path { d: "M22 21v-2a4 4 0 0 0-3-3.87" }
                path { d: "M16 3.13a4 4 0 0 1 0 7.75" }
            }
        },
    }
}

#[component]
fn DocNavIcon(index: usize) -> Element {
    match index {
        0 => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-4 shrink-0",
                ellipse { cx: "12", cy: "5", rx: "9", ry: "3" }
                path { d: "M3 5v14a9 3 0 0 0 18 0V5" }
                path { d: "M3 12a9 3 0 0 0 18 0" }
            }
        },
        1 => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-4 shrink-0",
                path { d: "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z" }
                path { d: "M14 2v4a2 2 0 0 0 2 2h4" }
                path { d: "M8 13h2" }
                path { d: "M14 13h2" }
                path { d: "M8 17h2" }
                path { d: "M14 17h2" }
            }
        },
        _ => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-4 shrink-0",
                path { d: "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z" }
                path { d: "M14 2v4a2 2 0 0 0 2 2h4" }
                path { d: "M10 9H8" }
                path { d: "M16 13H8" }
                path { d: "M16 17H8" }
            }
        },
    }
}

#[component]
fn SecondaryNavIcon(index: usize) -> Element {
    match index {
        0 => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-4 shrink-0",
                path { d: "M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" }
                circle { cx: "12", cy: "12", r: "3" }
            }
        },
        1 => rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "size-4 shrink-0",
                circle { cx: "12", cy: "12", r: "10" }
                path { d: "M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3" }
                path { d: "M12 17h.01" }
            }
        },
        _ => rsx! {
            Search { class: "size-4" }
        },
    }
}

#[component]
fn TrendIcon(up: bool, #[props(default = "size-4")] class: &'static str) -> Element {
    if up {
        rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "{class} shrink-0",
                polyline { points: "22 7 13.5 15.5 8.5 10.5 2 17" }
                polyline { points: "16 7 22 7 22 13" }
            }
        }
    } else {
        rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                class: "{class} shrink-0",
                polyline { points: "22 17 13.5 8.5 8.5 13.5 2 7" }
                polyline { points: "16 17 22 17 22 11" }
            }
        }
    }
}

#[component]
fn CirclePlusIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: "size-4 shrink-0",
            circle { cx: "12", cy: "12", r: "10" }
            path { d: "M8 12h8" }
            path { d: "M12 8v8" }
        }
    }
}

#[component]
fn PlusIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: "size-4 shrink-0",
            path { d: "M5 12h14" }
            path { d: "M12 5v14" }
        }
    }
}

#[component]
fn ColumnsIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: "size-4 shrink-0",
            rect { width: "18", height: "18", x: "3", y: "3", rx: "2" }
            path { d: "M12 3v18" }
        }
    }
}

#[component]
fn EllipsisVerticalIcon(#[props(default = "size-4")] class: &'static str) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: "{class} shrink-0",
            circle { cx: "12", cy: "12", r: "1" }
            circle { cx: "12", cy: "5", r: "1" }
            circle { cx: "12", cy: "19", r: "1" }
        }
    }
}

#[component]
fn FolderIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: "size-4 shrink-0",
            path { d: "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z" }
        }
    }
}

#[component]
fn ShareIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: "size-4 shrink-0",
            path { d: "M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8" }
            polyline { points: "16 6 12 2 8 6" }
            line { x1: "12", x2: "12", y1: "2", y2: "15" }
        }
    }
}

#[component]
fn TrashIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: "size-4 shrink-0",
            path { d: "M3 6h18" }
            path { d: "M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6" }
            path { d: "M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2" }
        }
    }
}

#[component]
fn UserCircleIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: "size-4 shrink-0",
            circle { cx: "12", cy: "12", r: "10" }
            circle { cx: "12", cy: "10", r: "3" }
            path { d: "M7 20.662V19a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v1.662" }
        }
    }
}

#[component]
fn CreditCardIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: "size-4 shrink-0",
            rect { width: "20", height: "14", x: "2", y: "5", rx: "2" }
            line { x1: "2", x2: "22", y1: "10", y2: "10" }
        }
    }
}

#[component]
fn BellIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: "size-4 shrink-0",
            path { d: "M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9" }
            path { d: "M10.3 21a1.94 1.94 0 0 0 3.4 0" }
        }
    }
}

#[component]
fn LogOutIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: "size-4 shrink-0",
            path { d: "M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4" }
            polyline { points: "16 17 21 12 16 7" }
            line { x1: "21", x2: "9", y1: "12", y2: "12" }
        }
    }
}

#[component]
fn ChevronsLeftIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: "size-4 shrink-0",
            path { d: "m11 17-5-5 5-5" }
            path { d: "m18 17-5-5 5-5" }
        }
    }
}

#[component]
fn ChevronsRightIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: "size-4 shrink-0",
            path { d: "m6 17 5-5-5-5" }
            path { d: "m13 17 5-5-5-5" }
        }
    }
}
