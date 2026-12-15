use dioxus::prelude::*;
use shadcn_dioxus::Table;

use crate::components::language_selector::{Language, Translations, use_current_language};

#[derive(Clone, Copy)]
enum PaymentStatus {
    Paid,
    Pending,
    Unpaid,
}

#[derive(Clone, Copy)]
enum PaymentMethod {
    CreditCard,
    PayPal,
    BankTransfer,
}

struct InvoiceRow {
    invoice: &'static str,
    status: PaymentStatus,
    amount: &'static str,
    method: PaymentMethod,
}

const INVOICES: &[InvoiceRow] = &[
    InvoiceRow {
        invoice: "INV001",
        status: PaymentStatus::Paid,
        amount: "$250.00",
        method: PaymentMethod::CreditCard,
    },
    InvoiceRow {
        invoice: "INV002",
        status: PaymentStatus::Pending,
        amount: "$150.00",
        method: PaymentMethod::PayPal,
    },
    InvoiceRow {
        invoice: "INV003",
        status: PaymentStatus::Unpaid,
        amount: "$350.00",
        method: PaymentMethod::BankTransfer,
    },
    InvoiceRow {
        invoice: "INV004",
        status: PaymentStatus::Paid,
        amount: "$450.00",
        method: PaymentMethod::CreditCard,
    },
    InvoiceRow {
        invoice: "INV005",
        status: PaymentStatus::Paid,
        amount: "$550.00",
        method: PaymentMethod::PayPal,
    },
    InvoiceRow {
        invoice: "INV006",
        status: PaymentStatus::Pending,
        amount: "$200.00",
        method: PaymentMethod::BankTransfer,
    },
    InvoiceRow {
        invoice: "INV007",
        status: PaymentStatus::Unpaid,
        amount: "$300.00",
        method: PaymentMethod::CreditCard,
    },
];

struct TableCopy {
    caption: &'static str,
    invoice: &'static str,
    status: &'static str,
    method: &'static str,
    amount: &'static str,
    paid: &'static str,
    pending: &'static str,
    unpaid: &'static str,
    credit_card: &'static str,
    paypal: &'static str,
    bank_transfer: &'static str,
    total: &'static str,
}

const TRANSLATIONS: Translations<TableCopy> = Translations {
    en: TableCopy {
        caption: "A list of your recent invoices.",
        invoice: "Invoice",
        status: "Status",
        method: "Method",
        amount: "Amount",
        paid: "Paid",
        pending: "Pending",
        unpaid: "Unpaid",
        credit_card: "Credit Card",
        paypal: "PayPal",
        bank_transfer: "Bank Transfer",
        total: "Total",
    },
    ar: TableCopy {
        caption: "قائمة بفواتيرك الأخيرة.",
        invoice: "الفاتورة",
        status: "الحالة",
        method: "الطريقة",
        amount: "المبلغ",
        paid: "مدفوع",
        pending: "قيد الانتظار",
        unpaid: "غير مدفوع",
        credit_card: "بطاقة ائتمانية",
        paypal: "PayPal",
        bank_transfer: "تحويل بنكي",
        total: "المجموع",
    },
    he: TableCopy {
        caption: "רשימת החשבוניות האחרונות שלך.",
        invoice: "חשבונית",
        status: "סטטוס",
        method: "שיטה",
        amount: "סכום",
        paid: "שולם",
        pending: "ממתין",
        unpaid: "לא שולם",
        credit_card: "כרטיס אשראי",
        paypal: "PayPal",
        bank_transfer: "העברה בנקאית",
        total: "סה\"כ",
    },
};

#[component]
pub fn TableRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();

    rsx! {
        Table::Root {
            "dir": dir_str,
            Table::Caption { "{t.caption}" }
            Table::Header {
                Table::Row {
                    Table::Head { class: "w-[100px]", "{t.invoice}" }
                    Table::Head { "{t.status}" }
                    Table::Head { "{t.method}" }
                    Table::Head { class: "text-end", "{t.amount}" }
                }
            }
            Table::Body {
                for row in INVOICES {
                    {
                        let status_label = match row.status {
                            PaymentStatus::Paid => t.paid,
                            PaymentStatus::Pending => t.pending,
                            PaymentStatus::Unpaid => t.unpaid,
                        };
                        let method_label = match row.method {
                            PaymentMethod::CreditCard => t.credit_card,
                            PaymentMethod::PayPal => t.paypal,
                            PaymentMethod::BankTransfer => t.bank_transfer,
                        };
                        rsx! {
                            Table::Row {
                                key: "{row.invoice}",
                                Table::Cell { class: "font-medium", "{row.invoice}" }
                                Table::Cell { "{status_label}" }
                                Table::Cell { "{method_label}" }
                                Table::Cell { class: "text-end", "{row.amount}" }
                            }
                        }
                    }
                }
            }
            Table::Footer {
                Table::Row {
                    Table::Cell { colspan: "3", "{t.total}" }
                    Table::Cell { class: "text-end", "$2,500.00" }
                }
            }
        }
    }
}
