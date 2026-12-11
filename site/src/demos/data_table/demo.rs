use std::cmp::Ordering;

use dioxus::prelude::*;
use shadcn_dioxus::icons::MoreHorizontal;
use shadcn_dioxus::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, CellRenderer, DataTable,
    DataTableAlign, DataTableColumn, DropdownMenu, DropdownMenuAlign, DropdownMenuContent,
    DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel, DropdownMenuSeparator,
    DropdownMenuTrigger, RowIdFn,
};

#[derive(Clone, Debug, PartialEq, Eq)]
struct Payment {
    id: &'static str,
    email: &'static str,
    status: &'static str,
    method: &'static str,
    amount_cents: u32,
}

fn payment_id(row: &Payment) -> String {
    row.id.to_string()
}

fn payment_status(row: &Payment) -> String {
    row.status.to_string()
}

fn payment_email(row: &Payment) -> String {
    row.email.to_string()
}

fn payment_method(row: &Payment) -> String {
    row.method.to_string()
}

fn payment_amount_text(row: &Payment) -> String {
    let dollars = row.amount_cents / 100;
    let cents = row.amount_cents % 100;
    format!("${dollars}.{cents:02}")
}

fn compare_amount(a: &Payment, b: &Payment) -> Ordering {
    a.amount_cents.cmp(&b.amount_cents)
}

fn render_status_cell(row: &Payment) -> Element {
    let variant = match row.status {
        "success" => BadgeVariant::Default,
        "processing" => BadgeVariant::Secondary,
        "failed" => BadgeVariant::Destructive,
        _ => BadgeVariant::Outline,
    };

    rsx! {
        Badge {
            variant: variant,
            class: "capitalize",
            "{row.status}"
        }
    }
}

fn render_amount_cell(row: &Payment) -> Element {
    let formatted = payment_amount_text(row);
    rsx! {
        span {
            class: "font-mono font-medium tabular-nums",
            "{formatted}"
        }
    }
}

fn sample_payments() -> Vec<Payment> {
    vec![
        Payment {
            id: "PAY-1001",
            email: "ken99@example.com",
            status: "success",
            method: "Credit Card",
            amount_cents: 31_600,
        },
        Payment {
            id: "PAY-1002",
            email: "abe45@example.com",
            status: "success",
            method: "ACH Transfer",
            amount_cents: 24_200,
        },
        Payment {
            id: "PAY-1003",
            email: "monserrat44@example.com",
            status: "processing",
            method: "Wire",
            amount_cents: 83_700,
        },
        Payment {
            id: "PAY-1004",
            email: "silas22@example.com",
            status: "failed",
            method: "Credit Card",
            amount_cents: 72_100,
        },
        Payment {
            id: "PAY-1005",
            email: "carmella@example.com",
            status: "pending",
            method: "SEPA",
            amount_cents: 12_500,
        },
        Payment {
            id: "PAY-1006",
            email: "elena.rossi@example.com",
            status: "success",
            method: "Credit Card",
            amount_cents: 54_000,
        },
        Payment {
            id: "PAY-1007",
            email: "marcus.chen@example.com",
            status: "processing",
            method: "ACH Transfer",
            amount_cents: 19_850,
        },
        Payment {
            id: "PAY-1008",
            email: "nadia.patel@example.com",
            status: "success",
            method: "Wire",
            amount_cents: 145_000,
        },
        Payment {
            id: "PAY-1009",
            email: "tobias.lind@example.com",
            status: "pending",
            method: "SEPA",
            amount_cents: 8_900,
        },
        Payment {
            id: "PAY-1010",
            email: "claire.dubois@example.com",
            status: "failed",
            method: "Credit Card",
            amount_cents: 41_250,
        },
    ]
}

#[component]
pub fn DataTableDemo() -> Element {
    let mut last_action = use_signal(|| Option::<String>::None);

    let columns = vec![
        DataTableColumn::new("status", "Status", payment_status)
            .with_sortable(true)
            .with_render_cell(render_status_cell),
        DataTableColumn::new("email", "Email", payment_email).with_sortable(true),
        DataTableColumn::new("method", "Method", payment_method),
        DataTableColumn::new("amount", "Amount", payment_amount_text)
            .with_sortable(true)
            .with_align(DataTableAlign::Right)
            .with_comparator(compare_amount)
            .with_render_cell(render_amount_cell),
        DataTableColumn::new("actions", "", payment_id)
            .with_hideable(false)
            .with_align(DataTableAlign::Right)
            .with_render_cell(CellRenderer::new(move |row: &Payment| {
                let id = row.id;
                let email = row.email;
                rsx! {
                    DropdownMenu {
                        DropdownMenuTrigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::IconXs,
                                        attributes: attrs,
                                        span { class: "sr-only", "Open menu" }
                                        MoreHorizontal {}
                                    }
                                }
                            }),
                        }
                        DropdownMenuContent {
                            align: DropdownMenuAlign::End,
                            class: "w-44",
                            DropdownMenuGroup {
                                DropdownMenuLabel { "Actions" }
                                DropdownMenuItem {
                                    on_select: move |_| {
                                        last_action.set(Some(format!("Copied payment ID {id}")));
                                    },
                                    "Copy payment ID"
                                }
                            }
                            DropdownMenuSeparator {}
                            DropdownMenuGroup {
                                DropdownMenuItem {
                                    on_select: move |_| {
                                        last_action.set(Some(format!("Viewing customer {email}")));
                                    },
                                    "View customer"
                                }
                                DropdownMenuItem {
                                    on_select: move |_| {
                                        last_action.set(Some(format!("Viewing details for {id}")));
                                    },
                                    "View payment details"
                                }
                            }
                        }
                    }
                }
            })),
    ];

    rsx! {
        div {
            class: "flex w-full max-w-3xl flex-col gap-2",
            DataTable::<Payment> {
                data: sample_payments(),
                columns: columns,
                row_id: RowIdFn(payment_id),
                filter_column: "email",
                filter_placeholder: "Filter emails...",
                enable_row_selection: true,
                enable_column_visibility: true,
                enable_pagination: true,
                page_size: 4,
                empty_message: "No matching payments found.",
            }
            if let Some(action) = last_action() {
                p {
                    class: "text-xs text-muted-foreground",
                    "{action}"
                }
            }
        }
    }
}
