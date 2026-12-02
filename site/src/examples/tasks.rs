use std::cmp::Ordering;

use dioxus::prelude::*;
use shadcn_dioxus::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, DataTable, DataTableColumn,
    DataTableState, RowIdFn,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskRow {
    pub id: &'static str,
    pub title: &'static str,
    pub label: &'static str,
    pub status: &'static str,
    pub priority: &'static str,
}

const SEED_TASKS: &[TaskRow] = &[
    TaskRow {
        id: "TASK-8782",
        title: "You can't compress the program without quantifying the open-source SSD pixel!",
        label: "Documentation",
        status: "In Progress",
        priority: "Medium",
    },
    TaskRow {
        id: "TASK-7878",
        title: "Try to calculate the EXE feed, maybe it will index the multi-byte pixel!",
        label: "Documentation",
        status: "Backlog",
        priority: "Medium",
    },
    TaskRow {
        id: "TASK-7839",
        title: "We need to bypass the neural TCP card for edge telemetry.",
        label: "Bug",
        status: "Todo",
        priority: "High",
    },
    TaskRow {
        id: "TASK-5562",
        title: "The SAS interface is down, bypass the open-source pixel to restore routing.",
        label: "Feature",
        status: "Backlog",
        priority: "Medium",
    },
    TaskRow {
        id: "TASK-8686",
        title: "I'll parse the wireless SSL protocol, that should driver the API panel.",
        label: "Feature",
        status: "Canceled",
        priority: "Medium",
    },
    TaskRow {
        id: "TASK-1280",
        title: "Use the digital TLS panel, then you can transmit the haptic system.",
        label: "Bug",
        status: "Done",
        priority: "High",
    },
    TaskRow {
        id: "TASK-7262",
        title: "The UTF8 application is down, parse the neural bandwidth to recover workers.",
        label: "Feature",
        status: "Done",
        priority: "High",
    },
    TaskRow {
        id: "TASK-1138",
        title: "Generating the driver won't do anything, quantify the 1080p SMTP bandwidth.",
        label: "Feature",
        status: "In Progress",
        priority: "Medium",
    },
    TaskRow {
        id: "TASK-7184",
        title: "We need to program the back-end THX pixel for hydration parity.",
        label: "Feature",
        status: "Todo",
        priority: "Low",
    },
    TaskRow {
        id: "TASK-5160",
        title: "Calculating the bus won't do anything, navigate the back-end JSON protocol.",
        label: "Documentation",
        status: "In Progress",
        priority: "High",
    },
    TaskRow {
        id: "TASK-5618",
        title: "Generating the driver won't do anything, index the online SSL application.",
        label: "Documentation",
        status: "Done",
        priority: "Medium",
    },
    TaskRow {
        id: "TASK-6699",
        title: "Transmit the auxiliary JBOD circuit to verify registry manifest output.",
        label: "Feature",
        status: "Backlog",
        priority: "Low",
    },
    TaskRow {
        id: "TASK-2858",
        title: "Audit keyboard roving focus across RTL pagination and breadcrumb trails.",
        label: "Bug",
        status: "Todo",
        priority: "High",
    },
    TaskRow {
        id: "TASK-9864",
        title: "Verify zero-JS SVG chart tooltip anchoring on narrow viewports.",
        label: "Feature",
        status: "Done",
        priority: "Low",
    },
    TaskRow {
        id: "TASK-8404",
        title: "Document V2 Base62 preset encoding bit-layout in schema guide.",
        label: "Documentation",
        status: "In Progress",
        priority: "Medium",
    },
];

const STATUS_FILTERS: &[&str] = &["All", "Backlog", "Todo", "In Progress", "Done", "Canceled"];

fn task_id(row: &TaskRow) -> String {
    row.id.to_string()
}

fn task_title(row: &TaskRow) -> String {
    row.title.to_string()
}

fn task_status(row: &TaskRow) -> String {
    row.status.to_string()
}

fn task_priority(row: &TaskRow) -> String {
    row.priority.to_string()
}

fn priority_rank(priority: &str) -> u8 {
    match priority {
        "High" => 3,
        "Medium" => 2,
        "Low" => 1,
        _ => 0,
    }
}

fn compare_priority(a: &TaskRow, b: &TaskRow) -> Ordering {
    priority_rank(a.priority).cmp(&priority_rank(b.priority))
}

fn render_title_cell(row: &TaskRow) -> Element {
    rsx! {
        div {
            class: "flex max-w-[460px] items-center gap-2",
            Badge {
                variant: BadgeVariant::Outline,
                class: "shrink-0",
                "{row.label}"
            }
            span {
                class: "truncate font-medium text-foreground",
                "{row.title}"
            }
        }
    }
}

fn render_status_cell(row: &TaskRow) -> Element {
    let variant = match row.status {
        "Done" => BadgeVariant::Default,
        "In Progress" => BadgeVariant::Secondary,
        "Canceled" => BadgeVariant::Destructive,
        _ => BadgeVariant::Outline,
    };
    rsx! {
        Badge {
            variant: variant,
            "{row.status}"
        }
    }
}

fn render_priority_cell(row: &TaskRow) -> Element {
    let variant = match row.priority {
        "High" => BadgeVariant::Destructive,
        "Medium" => BadgeVariant::Secondary,
        _ => BadgeVariant::Outline,
    };
    rsx! {
        Badge {
            variant: variant,
            "{row.priority}"
        }
    }
}

fn task_columns() -> Vec<DataTableColumn<TaskRow>> {
    vec![
        DataTableColumn::new("id", "Task", task_id)
            .with_sortable(true)
            .with_hideable(false),
        DataTableColumn::new("title", "Title", task_title)
            .with_sortable(true)
            .with_render_cell(render_title_cell),
        DataTableColumn::new("status", "Status", task_status)
            .with_sortable(true)
            .with_render_cell(render_status_cell),
        DataTableColumn::new("priority", "Priority", task_priority)
            .with_sortable(true)
            .with_comparator(compare_priority)
            .with_render_cell(render_priority_cell),
    ]
}

/// Full-page Tasks issue tracker showcase powered by Wave B6 `DataTable<TaskRow>`.
#[component]
pub fn TasksExample() -> Element {
    let mut selected_status = use_signal(|| "All".to_string());
    let mut table_state = use_signal(|| DataTableState::with_page_size(8));

    let active_status = selected_status();
    let filtered_tasks: Vec<TaskRow> = SEED_TASKS
        .iter()
        .filter(|task| active_status == "All" || task.status == active_status.as_str())
        .cloned()
        .collect();
    let selected_count = table_state.read().selected_count();

    rsx! {
        div {
            class: "space-y-5 rounded-xl border border-border bg-background p-4 shadow-xs sm:p-6",
            "data-example": "tasks",

            div {
                class: "flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between",
                div {
                    class: "space-y-1",
                    h2 {
                        class: "text-2xl font-bold tracking-tight text-foreground",
                        "Welcome back!"
                    }
                    p {
                        class: "text-sm text-muted-foreground",
                        "Here's a list of your tasks for this sprint ({SEED_TASKS.len()} total, {selected_count} selected)."
                    }
                }
                if selected_count > 0 {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        on_click: move |_| {
                            table_state.write().row_selection.clear();
                        },
                        "Clear selection ({selected_count})"
                    }
                }
            }

            // Status filter chips
            div {
                class: "flex flex-wrap items-center gap-1.5",
                role: "group",
                "aria-label": "Filter tasks by status",
                for status in STATUS_FILTERS {
                    {
                        let is_active = active_status == *status;
                        let count = if *status == "All" {
                            SEED_TASKS.len()
                        } else {
                            SEED_TASKS.iter().filter(|t| t.status == *status).count()
                        };
                        let status_owned = (*status).to_string();
                        rsx! {
                            Button {
                                key: "{status}",
                                variant: if is_active { ButtonVariant::Default } else { ButtonVariant::Outline },
                                size: ButtonSize::Sm,
                                on_click: move |_| {
                                    selected_status.set(status_owned.clone());
                                    table_state.write().pagination.page_index = 0;
                                },
                                "{status} ({count})"
                            }
                        }
                    }
                }
            }

            DataTable::<TaskRow> {
                data: filtered_tasks,
                columns: task_columns(),
                row_id: RowIdFn(task_id),
                state: Some(table_state),
                filter_column: Some("title".to_string()),
                filter_placeholder: "Filter tasks by title...",
                enable_row_selection: true,
                enable_column_visibility: true,
                enable_pagination: true,
                page_size: 8,
                empty_message: "No matching tasks found.",
            }
        }
    }
}
