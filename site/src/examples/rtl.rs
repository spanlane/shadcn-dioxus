use dioxus::prelude::*;
use shadcn_dioxus::icons::{ChevronLeft, ChevronRight};
use shadcn_dioxus::ui::direction::{Direction, DirectionProvider};
use shadcn_dioxus::{
    Badge, BadgeVariant, Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList,
    BreadcrumbPage, BreadcrumbSeparator, Button, ButtonSize, ButtonVariant, Card, CardContent,
    CardDescription, CardFooter, CardHeader, CardTitle, Checkbox, CheckedState, Pagination,
    PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink, PaginationNext,
    PaginationPrevious, Progress, Switch, Tabs, TabsContent, TabsDirection, TabsList, TabsTrigger,
};

/// Full Right-to-Left (RTL) showcase wrapped in both `DirectionProvider(Rtl)` and `dir="rtl"`.
#[component]
pub fn RtlExample() -> Element {
    let mut notifications = use_signal(|| true);
    let mut auto_sync = use_signal(|| false);
    let mut agree_terms = use_signal(|| CheckedState::Checked);
    let mut subscribe_updates = use_signal(|| CheckedState::Unchecked);
    let mut progress_val = use_signal(|| 64.0_f64);
    let mut current_page = use_signal(|| 2usize);

    let pct = progress_val();
    let active_page = current_page();

    rsx! {
        DirectionProvider {
            dir: Some(Direction::Rtl),
            div {
                dir: "rtl",
                class: "space-y-6 rounded-xl border border-border bg-background p-4 shadow-xs sm:p-6",
                "data-example": "rtl",

                // Top Breadcrumb & directional header
                div {
                    class: "flex flex-col gap-3 border-b border-border pb-4 sm:flex-row sm:items-center sm:justify-between",
                    div {
                        class: "space-y-2",
                        Breadcrumb {
                            BreadcrumbList {
                                BreadcrumbItem {
                                    BreadcrumbLink { href: "#rtl-home", "الرئيسية" }
                                }
                                BreadcrumbSeparator {}
                                BreadcrumbItem {
                                    BreadcrumbLink { href: "#rtl-components", "المكونات" }
                                }
                                BreadcrumbSeparator {}
                                BreadcrumbItem {
                                    BreadcrumbPage { "عرض RTL" }
                                }
                            }
                        }
                        div {
                            class: "flex flex-wrap items-center gap-2",
                            h2 {
                                class: "text-2xl font-bold tracking-tight text-foreground",
                                "واجهة من اليمين إلى اليسار"
                            }
                            Badge {
                                variant: BadgeVariant::Default,
                                "جديد · RTL"
                            }
                        }
                    }

                    // Directional action buttons exercising cn-rtl-flip
                    div {
                        class: "flex flex-wrap items-center gap-2",
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            on_click: move |_| {
                                let next = (progress_val() - 12.0).max(0.0);
                                progress_val.set(next);
                            },
                            ChevronLeft { class: "cn-rtl-flip size-4" }
                            "السابق"
                        }
                        Button {
                            variant: ButtonVariant::Default,
                            size: ButtonSize::Sm,
                            on_click: move |_| {
                                let next = (progress_val() + 12.0).min(100.0);
                                progress_val.set(next);
                            },
                            "التالي"
                            ChevronRight { class: "cn-rtl-flip size-4" }
                        }
                    }
                }

                // RTL Tabs
                Tabs {
                    default_value: "overview",
                    dir: Some(TabsDirection::Rtl),
                    class: "space-y-4",
                    TabsList {
                        TabsTrigger { value: "overview", "نظرة عامة" }
                        TabsTrigger { value: "controls", "عناصر التحكم" }
                        TabsTrigger { value: "navigation", "التنقل" }
                    }

                    TabsContent {
                        value: "overview",
                        class: "grid gap-4 md:grid-cols-2",
                        Card {
                            CardHeader {
                                has_description: true,
                                CardTitle { "تقدم المشروع" }
                                CardDescription { "اكتمال مهام التوطين ودعم الاتجاه ثنائي اللغة." }
                            }
                            CardContent {
                                class: "space-y-4",
                                div {
                                    class: "flex items-center justify-between text-sm",
                                    span { "نسبة الإنجاز" }
                                    span { class: "font-mono font-semibold tabular-nums", "{pct:.0}%" }
                                }
                                Progress { value: Some(pct) }
                                div {
                                    class: "flex flex-wrap gap-2",
                                    Badge { variant: BadgeVariant::Secondary, "الترجمة مكتملة" }
                                    Badge { variant: BadgeVariant::Outline, "الأيقونات معكوسة" }
                                }
                            }
                            CardFooter {
                                class: "justify-between gap-2",
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    on_click: move |_| progress_val.set(25.0),
                                    "25%"
                                }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    on_click: move |_| progress_val.set(64.0),
                                    "64%"
                                }
                                Button {
                                    variant: ButtonVariant::Default,
                                    size: ButtonSize::Sm,
                                    on_click: move |_| progress_val.set(100.0),
                                    "100%"
                                }
                            }
                        }

                        Card {
                            CardHeader {
                                has_description: true,
                                CardTitle { "تفضيلات الحساب" }
                                CardDescription { "اختبار مفاتيح التبديل ومربعات الاختيار في وضع RTL." }
                            }
                            CardContent {
                                class: "space-y-4",
                                div {
                                    class: "flex items-center justify-between gap-4",
                                    div {
                                        p { class: "text-sm font-medium text-foreground", "إشعارات فورية" }
                                        p { class: "text-xs text-muted-foreground", "تلقي تنبيهات التحديثات الجديدة." }
                                    }
                                    Switch {
                                        checked: Some(notifications()),
                                        on_checked_change: move |v: bool| notifications.set(v),
                                    }
                                }
                                div {
                                    class: "flex items-center justify-between gap-4",
                                    div {
                                        p { class: "text-sm font-medium text-foreground", "المزامنة التلقائية" }
                                        p { class: "text-xs text-muted-foreground", "حفظ الإعدادات عبر جميع الأجهزة." }
                                    }
                                    Switch {
                                        checked: Some(auto_sync()),
                                        on_checked_change: move |v: bool| auto_sync.set(v),
                                    }
                                }
                                div {
                                    class: "space-y-2.5 border-t border-border pt-3",
                                    div {
                                        class: "flex items-center gap-2.5",
                                        Checkbox {
                                            id: "rtl-terms",
                                            checked: Some(agree_terms()),
                                            on_checked_change: move |st: CheckedState| agree_terms.set(st),
                                        }
                                        label {
                                            r#for: "rtl-terms",
                                            class: "text-sm text-foreground",
                                            "أوافق على شروط الخدمة وسياسة الخصوصية"
                                        }
                                    }
                                    div {
                                        class: "flex items-center gap-2.5",
                                        Checkbox {
                                            id: "rtl-updates",
                                            checked: Some(subscribe_updates()),
                                            on_checked_change: move |st: CheckedState| subscribe_updates.set(st),
                                        }
                                        label {
                                            r#for: "rtl-updates",
                                            class: "text-sm text-foreground",
                                            "الاشتراك في النشرة الأسبوعية للمطورين"
                                        }
                                    }
                                }
                            }
                        }
                    }

                    TabsContent {
                        value: "controls",
                        Card {
                            CardHeader {
                                has_description: true,
                                CardTitle { "عكس الأيقونات الاتجاهية" }
                                CardDescription { "تُعكس الأسهم تلقائياً عبر الصنف cn-rtl-flip داخل [dir=\"rtl\"]." }
                            }
                            CardContent {
                                class: "flex flex-wrap items-center gap-3",
                                Button {
                                    variant: ButtonVariant::Default,
                                    "متابعة الإعداد"
                                    ChevronRight { class: "cn-rtl-flip size-4" }
                                }
                                Button {
                                    variant: ButtonVariant::Secondary,
                                    ChevronLeft { class: "cn-rtl-flip size-4" }
                                    "العودة للخلف"
                                }
                                Badge { variant: BadgeVariant::Outline, "Direction::Rtl" }
                            }
                        }
                    }

                    TabsContent {
                        value: "navigation",
                        Card {
                            CardHeader {
                                has_description: true,
                                CardTitle { "التنقل والترقيم" }
                                CardDescription { "الصفحة الحالية: {active_page} من 5" }
                            }
                            CardContent {
                                Pagination {
                                    PaginationContent {
                                        PaginationItem {
                                            PaginationPrevious {
                                                text: "السابق",
                                                href: "#rtl-prev",
                                                on_click: move |evt: MouseEvent| {
                                                    evt.prevent_default();
                                                    current_page.set(current_page().saturating_sub(1).max(1));
                                                },
                                            }
                                        }
                                        for page_num in 1..=3usize {
                                            PaginationItem {
                                                key: "{page_num}",
                                                PaginationLink {
                                                    href: "#rtl-page-{page_num}",
                                                    is_active: active_page == page_num,
                                                    on_click: move |evt: MouseEvent| {
                                                        evt.prevent_default();
                                                        current_page.set(page_num);
                                                    },
                                                    "{page_num}"
                                                }
                                            }
                                        }
                                        PaginationItem {
                                            PaginationEllipsis {}
                                        }
                                        PaginationItem {
                                            PaginationLink {
                                                href: "#rtl-page-5",
                                                is_active: active_page == 5,
                                                on_click: move |evt: MouseEvent| {
                                                    evt.prevent_default();
                                                    current_page.set(5);
                                                },
                                                "5"
                                            }
                                        }
                                        PaginationItem {
                                            PaginationNext {
                                                text: "التالي",
                                                href: "#rtl-next",
                                                on_click: move |evt: MouseEvent| {
                                                    evt.prevent_default();
                                                    current_page.set((current_page() + 1).min(5));
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Always-visible RTL Pagination footer
                div {
                    class: "border-t border-border pt-4",
                    Pagination {
                        PaginationContent {
                            PaginationItem {
                                PaginationPrevious {
                                    text: "السابق",
                                    href: "#rtl-footer-prev",
                                    on_click: move |evt: MouseEvent| {
                                        evt.prevent_default();
                                        current_page.set(current_page().saturating_sub(1).max(1));
                                    },
                                }
                            }
                            for page_num in 1..=3usize {
                                PaginationItem {
                                    key: "footer-{page_num}",
                                    PaginationLink {
                                        href: "#rtl-footer-page-{page_num}",
                                        is_active: active_page == page_num,
                                        on_click: move |evt: MouseEvent| {
                                            evt.prevent_default();
                                            current_page.set(page_num);
                                        },
                                        "{page_num}"
                                    }
                                }
                            }
                            PaginationItem {
                                PaginationEllipsis {}
                            }
                            PaginationItem {
                                PaginationNext {
                                    text: "التالي",
                                    href: "#rtl-footer-next",
                                    on_click: move |evt: MouseEvent| {
                                        evt.prevent_default();
                                        current_page.set((current_page() + 1).min(5));
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
