use std::cmp::Ordering;

use dioxus::prelude::*;
use shadcn_dioxus::icons::MoreHorizontal;
use shadcn_dioxus::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, CellRenderer, DataTable,
    DataTableAlign, DataTableColumn, Direction, DropdownMenu, DropdownMenuAlign,
    DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel,
    DropdownMenuSeparator, DropdownMenuTrigger, RowIdFn,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct DataTableCopy {
    filter_emails: &'static str,
    status: &'static str,
    email: &'static str,
    amount: &'static str,
    actions: &'static str,
    copy_payment_id: &'static str,
    view_customer: &'static str,
    view_payment_details: &'static str,
    open_menu: &'static str,
    no_results: &'static str,
    success: &'static str,
    processing: &'static str,
    failed: &'static str,
    pending: &'static str,
}

const TRANSLATIONS: Translations<DataTableCopy> = Translations {
    en: DataTableCopy {
        filter_emails: "Filter emails...",
        status: "Status",
        email: "Email",
        amount: "Amount",
        actions: "Actions",
        copy_payment_id: "Copy payment ID",
        view_customer: "View customer",
        view_payment_details: "View payment details",
        open_menu: "Open menu",
        no_results: "No results.",
        success: "Success",
        processing: "Processing",
        failed: "Failed",
        pending: "Pending",
    },
    ar: DataTableCopy {
        filter_emails: "تصفية البريد الإلكتروني...",
        status: "الحالة",
        email: "البريد الإلكتروني",
        amount: "المبلغ",
        actions: "الإجراءات",
        copy_payment_id: "نسخ معرف الدفع",
        view_customer: "عرض العميل",
        view_payment_details: "عرض تفاصيل الدفع",
        open_menu: "فتح القائمة",
        no_results: "لا توجد نتائج.",
        success: "ناجح",
        processing: "قيد المعالجة",
        failed: "فشل",
        pending: "قيد الانتظار",
    },
    he: DataTableCopy {
        filter_emails: "סנן אימיילים...",
        status: "סטטוס",
        email: "אימייל",
        amount: "סכום",
        actions: "פעולות",
        copy_payment_id: "העתק מזהה תשלום",
        view_customer: "צפה בלקוח",
        view_payment_details: "צפה בפרטי תשלום",
        open_menu: "פתח תפריט",
        no_results: "אין תוצאות.",
        success: "הצליח",
        processing: "מעבד",
        failed: "נכשל",
        pending: "ממתין",
    },
};

#[derive(Clone, Debug, PartialEq, Eq)]
struct Payment {
    id: &'static str,
    email: &'static str,
    status: &'static str,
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

fn payment_amount(row: &Payment) -> String {
    format!("${}.{:02}", row.amount_cents / 100, row.amount_cents % 100)
}

fn compare_amount(a: &Payment, b: &Payment) -> Ordering {
    a.amount_cents.cmp(&b.amount_cents)
}

fn sample_payments() -> Vec<Payment> {
    vec![
        Payment {
            id: "m5gr84i9",
            email: "ken99@example.com",
            status: "success",
            amount_cents: 31_600,
        },
        Payment {
            id: "3u1reuv4",
            email: "abe45@example.com",
            status: "success",
            amount_cents: 24_200,
        },
        Payment {
            id: "derv1ws0",
            email: "monserrat44@example.com",
            status: "processing",
            amount_cents: 83_700,
        },
        Payment {
            id: "5kma53ae",
            email: "silas22@example.com",
            status: "success",
            amount_cents: 87_400,
        },
        Payment {
            id: "bhqecj4p",
            email: "carmella@example.com",
            status: "failed",
            amount_cents: 72_100,
        },
    ]
}

#[component]
pub fn DataTableRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir();
    let dir_str = lang.dir_str();
    let data_lang = (dir == Direction::Rtl).then_some(lang.code());
    let mut last_action = use_signal(|| Option::<String>::None);

    let success_label = t.success;
    let processing_label = t.processing;
    let failed_label = t.failed;
    let pending_label = t.pending;
    let open_menu_label = t.open_menu;
    let actions_label = t.actions;
    let copy_label = t.copy_payment_id;
    let view_customer_label = t.view_customer;
    let view_details_label = t.view_payment_details;

    let columns = vec![
        DataTableColumn::new("status", t.status, payment_status)
            .with_sortable(true)
            .with_render_cell(CellRenderer::new(move |row: &Payment| {
                let (variant, text) = match row.status {
                    "success" => (BadgeVariant::Default, success_label),
                    "processing" => (BadgeVariant::Secondary, processing_label),
                    "failed" => (BadgeVariant::Destructive, failed_label),
                    _ => (BadgeVariant::Outline, pending_label),
                };
                rsx! {
                    Badge { variant: variant, "{text}" }
                }
            })),
        DataTableColumn::new("email", t.email, payment_email).with_sortable(true),
        DataTableColumn::new("amount", t.amount, payment_amount)
            .with_sortable(true)
            .with_align(DataTableAlign::Right)
            .with_comparator(compare_amount),
        DataTableColumn::new("actions", "", payment_id)
            .with_hideable(false)
            .with_align(DataTableAlign::Right)
            .with_render_cell(CellRenderer::new(move |row: &Payment| {
                let id = row.id;
                rsx! {
                    DropdownMenu {
                        dir: Some(dir),
                        DropdownMenuTrigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::IconXs,
                                        attributes: attrs,
                                        span { class: "sr-only", "{open_menu_label}" }
                                        MoreHorizontal {}
                                    }
                                }
                            }),
                        }
                        DropdownMenuContent {
                            align: DropdownMenuAlign::End,
                            class: "w-44",
                            "dir": dir_str,
                            "data-lang": data_lang,
                            DropdownMenuGroup {
                                DropdownMenuLabel { "{actions_label}" }
                                DropdownMenuItem {
                                    on_select: move |_| {
                                        last_action.set(Some(format!("{copy_label}: {id}")));
                                    },
                                    "{copy_label}"
                                }
                            }
                            DropdownMenuSeparator {}
                            DropdownMenuGroup {
                                DropdownMenuItem {
                                    on_select: move |_| {
                                        last_action.set(Some(format!("{view_customer_label}: {id}")));
                                    },
                                    "{view_customer_label}"
                                }
                                DropdownMenuItem {
                                    on_select: move |_| {
                                        last_action.set(Some(format!("{view_details_label}: {id}")));
                                    },
                                    "{view_details_label}"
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
                filter_placeholder: t.filter_emails,
                enable_row_selection: true,
                enable_column_visibility: true,
                enable_pagination: true,
                page_size: 4,
                empty_message: t.no_results,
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
