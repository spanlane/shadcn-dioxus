use dioxus::prelude::*;
use shadcn_dioxus::{
    Table, TableBody, TableCaption, TableCell, TableFooter, TableHead, TableHeader, TableRow,
};

#[component]
pub fn TableDemo() -> Element {
    let invoices = [
        ("INV001", "Paid", "Credit Card", "$250.00"),
        ("INV002", "Pending", "PayPal", "$150.00"),
        ("INV003", "Unpaid", "Bank Transfer", "$350.00"),
        ("INV004", "Paid", "Credit Card", "$450.00"),
    ];

    rsx! {
        div {
            class: "w-full max-w-lg",
            Table {
                TableCaption { "A list of your recent invoices." }
                TableHeader {
                    TableRow {
                        TableHead { class: "w-[100px]", "Invoice" }
                        TableHead { "Status" }
                        TableHead { "Method" }
                        TableHead { class: "text-right", "Amount" }
                    }
                }
                TableBody {
                    for (invoice, status, method, amount) in invoices {
                        TableRow {
                            key: "{invoice}",
                            TableCell { class: "font-medium", "{invoice}" }
                            TableCell { "{status}" }
                            TableCell { "{method}" }
                            TableCell { class: "text-right", "{amount}" }
                        }
                    }
                }
                TableFooter {
                    TableRow {
                        TableCell { colspan: "3", "Total" }
                        TableCell { class: "text-right", "$1,200.00" }
                    }
                }
            }
        }
    }
}
