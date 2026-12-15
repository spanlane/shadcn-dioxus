use std::collections::BTreeSet;

use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, CheckedState, Table};

struct MemberRow {
    id: &'static str,
    name: &'static str,
    email: &'static str,
    role: &'static str,
}

const ROWS: &[MemberRow] = &[
    MemberRow {
        id: "1",
        name: "Sarah Chen",
        email: "sarah.chen@example.com",
        role: "Admin",
    },
    MemberRow {
        id: "2",
        name: "Marcus Rodriguez",
        email: "marcus.rodriguez@example.com",
        role: "User",
    },
    MemberRow {
        id: "3",
        name: "Priya Patel",
        email: "priya.patel@example.com",
        role: "User",
    },
    MemberRow {
        id: "4",
        name: "David Kim",
        email: "david.kim@example.com",
        role: "Editor",
    },
];

#[component]
pub fn CheckboxTable() -> Element {
    let mut selected = use_signal(|| BTreeSet::from(["1"]));
    let current = selected();
    let header_state = if current.is_empty() {
        CheckedState::Unchecked
    } else if current.len() == ROWS.len() {
        CheckedState::Checked
    } else {
        CheckedState::Indeterminate
    };

    rsx! {
        Table::Root {
            Table::Header {
                Table::Row {
                    Table::Head { class: "w-8", has_checkbox: true,
                        Checkbox {
                            id: "checkbox-table-select-all",
                            "aria-label": "Select all rows",
                            checked: Some(header_state),
                            on_checked_change: move |next: CheckedState| {
                                if next == CheckedState::Checked {
                                    selected.set(ROWS.iter().map(|r| r.id).collect());
                                } else {
                                    selected.set(BTreeSet::new());
                                }
                            },
                        }
                    }
                    Table::Head { "Name" }
                    Table::Head { "Email" }
                    Table::Head { "Role" }
                }
            }
            Table::Body {
                for row in ROWS {
                    {
                        let row_id = row.id;
                        let is_selected = current.contains(row_id);
                        let row_state = if is_selected {
                            CheckedState::Checked
                        } else {
                            CheckedState::Unchecked
                        };
                        rsx! {
                            Table::Row {
                                key: "{row_id}",
                                "data-state": if is_selected { Some("selected") } else { None },
                                Table::Cell { has_checkbox: true,
                                    Checkbox {
                                        id: "checkbox-table-row-{row_id}",
                                        "aria-label": "Select {row.name}",
                                        checked: Some(row_state),
                                        on_checked_change: move |next: CheckedState| {
                                            let mut updated = selected();
                                            if next == CheckedState::Checked {
                                                updated.insert(row_id);
                                            } else {
                                                updated.remove(row_id);
                                            }
                                            selected.set(updated);
                                        },
                                    }
                                }
                                Table::Cell { class: "font-medium", "{row.name}" }
                                Table::Cell { "{row.email}" }
                                Table::Cell { "{row.role}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
