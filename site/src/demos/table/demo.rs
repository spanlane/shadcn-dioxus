use dioxus::prelude::*;
use shadcn_dioxus::Table;

struct Invoice {
    invoice: &'static str,
    payment_status: &'static str,
    total_amount: &'static str,
    payment_method: &'static str,
}

const INVOICES: &[Invoice] = &[
    Invoice {
        invoice: "INV001",
        payment_status: "Paid",
        total_amount: "$250.00",
        payment_method: "Credit Card",
    },
    Invoice {
        invoice: "INV002",
        payment_status: "Pending",
        total_amount: "$150.00",
        payment_method: "PayPal",
    },
    Invoice {
        invoice: "INV003",
        payment_status: "Unpaid",
        total_amount: "$350.00",
        payment_method: "Bank Transfer",
    },
    Invoice {
        invoice: "INV004",
        payment_status: "Paid",
        total_amount: "$450.00",
        payment_method: "Credit Card",
    },
    Invoice {
        invoice: "INV005",
        payment_status: "Paid",
        total_amount: "$550.00",
        payment_method: "PayPal",
    },
    Invoice {
        invoice: "INV006",
        payment_status: "Pending",
        total_amount: "$200.00",
        payment_method: "Bank Transfer",
    },
    Invoice {
        invoice: "INV007",
        payment_status: "Unpaid",
        total_amount: "$300.00",
        payment_method: "Credit Card",
    },
];

#[component]
pub fn TableDemo() -> Element {
    rsx! {
        Table::Root {
            Table::Caption { "A list of your recent invoices." }
            Table::Header {
                Table::Row {
                    Table::Head { class: "w-[100px]", "Invoice" }
                    Table::Head { "Status" }
                    Table::Head { "Method" }
                    Table::Head { class: "text-end", "Amount" }
                }
            }
            Table::Body {
                for item in INVOICES {
                    Table::Row {
                        key: "{item.invoice}",
                        Table::Cell { class: "font-medium", "{item.invoice}" }
                        Table::Cell { "{item.payment_status}" }
                        Table::Cell { "{item.payment_method}" }
                        Table::Cell { class: "text-end", "{item.total_amount}" }
                    }
                }
            }
            Table::Footer {
                Table::Row {
                    Table::Cell { colspan: "3", "Total" }
                    Table::Cell { class: "text-end", "$2,500.00" }
                }
            }
        }
    }
}
