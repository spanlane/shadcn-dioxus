use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, Input, Label, Tabs, TabsContent, TabsList, TabsListVariant, TabsTrigger,
};

#[component]
pub fn TabsDemo() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-6",
            Tabs {
                default_value: "account",
                class: "w-full",
                TabsList {
                    TabsTrigger { value: "account", "Account" }
                    TabsTrigger { value: "password", "Password" }
                }
                TabsContent {
                    value: "account",
                    class: "mt-3 rounded-lg border p-4",
                    div {
                        class: "grid gap-3",
                        div {
                            class: "grid gap-1.5",
                            Label { r#for: "tabs-demo-name", "Display Name" }
                            Input { id: "tabs-demo-name", value: "Pedro Duarte" }
                        }
                        div {
                            Button { size: ButtonSize::Sm, "Save changes" }
                        }
                    }
                }
                TabsContent {
                    value: "password",
                    class: "mt-3 rounded-lg border p-4",
                    div {
                        class: "grid gap-3",
                        div {
                            class: "grid gap-1.5",
                            Label { r#for: "tabs-demo-current", "Current Password" }
                            Input { id: "tabs-demo-current", r#type: "password", placeholder: "••••••••" }
                        }
                        div {
                            Button { size: ButtonSize::Sm, "Update password" }
                        }
                    }
                }
            }
            Tabs {
                default_value: "overview",
                class: "w-full",
                TabsList {
                    variant: TabsListVariant::Line,
                    TabsTrigger { value: "overview", "Overview" }
                    TabsTrigger { value: "analytics", "Analytics" }
                    TabsTrigger { value: "reports", "Reports" }
                }
                TabsContent {
                    value: "overview",
                    class: "mt-2 text-sm text-muted-foreground",
                    "High-level project metrics and activity summary."
                }
                TabsContent {
                    value: "analytics",
                    class: "mt-2 text-sm text-muted-foreground",
                    "Traffic trends and conversion breakdowns."
                }
                TabsContent {
                    value: "reports",
                    class: "mt-2 text-sm text-muted-foreground",
                    "Exportable CSV and PDF compliance reports."
                }
            }
        }
    }
}
