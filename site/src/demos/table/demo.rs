use dioxus::prelude::*;
use shadcn_dioxus::{
    Table, TableBody, TableCaption, TableCell, TableFooter, TableHead, TableHeader, TableRow,
};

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
        Table {
            TableCaption { "A list of your recent invoices." }
            TableHeader {
                TableRow {
                    TableHead { class: "w-[100px]", "Invoice" }
                    TableHead { "Status" }
                    TableHead { "Method" }
                    TableHead { class: "text-end", "Amount" }
                }
            }
            TableBody {
                for item in INVOICES {
                    TableRow {
                        key: "{item.invoice}",
                        TableCell { class: "font-medium", "{item.invoice}" }
                        TableCell { "{item.payment_status}" }
                        TableCell { "{item.payment_method}" }
                        TableCell { class: "text-end", "{item.total_amount}" }
                    }
                }
            }
            TableFooter {
                TableRow {
                    TableCell { colspan: "3", "Total" }
                    TableCell { class: "text-end", "$2,500.00" }
                }
            }
        }
    }
}
