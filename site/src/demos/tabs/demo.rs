use dioxus::prelude::*;
use shadcn_dioxus::{
    Card, CardContent, CardDescription, CardHeader, CardTitle, Tabs, TabsContent, TabsList,
    TabsTrigger,
};

#[component]
pub fn TabsDemo() -> Element {
    rsx! {
        Tabs {
            default_value: "overview",
            class: "w-[400px]",
            TabsList {
                TabsTrigger { value: "overview", "Overview" }
                TabsTrigger { value: "analytics", "Analytics" }
                TabsTrigger { value: "reports", "Reports" }
                TabsTrigger { value: "settings", "Settings" }
            }
            TabsContent {
                value: "overview",
                Card {
                    CardHeader {
                        CardTitle { "Overview" }
                        CardDescription {
                            "View your key metrics and recent project activity. Track progress across all your active projects."
                        }
                    }
                    CardContent {
                        class: "text-sm text-muted-foreground",
                        "You have 12 active projects and 3 pending tasks."
                    }
                }
            }
            TabsContent {
                value: "analytics",
                Card {
                    CardHeader {
                        CardTitle { "Analytics" }
                        CardDescription {
                            "Track performance and user engagement metrics. Monitor trends and identify growth opportunities."
                        }
                    }
                    CardContent {
                        class: "text-sm text-muted-foreground",
                        "Page views are up 25% compared to last month."
                    }
                }
            }
            TabsContent {
                value: "reports",
                Card {
                    CardHeader {
                        CardTitle { "Reports" }
                        CardDescription {
                            "Generate and download your detailed reports. Export data in multiple formats for analysis."
                        }
                    }
                    CardContent {
                        class: "text-sm text-muted-foreground",
                        "You have 5 reports ready and available to export."
                    }
                }
            }
            TabsContent {
                value: "settings",
                Card {
                    CardHeader {
                        CardTitle { "Settings" }
                        CardDescription {
                            "Manage your account preferences and options. Customize your experience to fit your needs."
                        }
                    }
                    CardContent {
                        class: "text-sm text-muted-foreground",
                        "Configure notifications, security, and themes."
                    }
                }
            }
        }
    }
}
