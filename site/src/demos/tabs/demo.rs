use dioxus::prelude::*;
use shadcn_dioxus::{Card, Tabs};

#[component]
pub fn TabsDemo() -> Element {
    rsx! {
        Tabs::Root {
            default_value: "overview",
            class: "w-[400px]",
            Tabs::List {
                Tabs::Trigger { value: "overview", "Overview" }
                Tabs::Trigger { value: "analytics", "Analytics" }
                Tabs::Trigger { value: "reports", "Reports" }
                Tabs::Trigger { value: "settings", "Settings" }
            }
            Tabs::Content {
                value: "overview",
                Card::Root {
                    Card::Header {
                        Card::Title { "Overview" }
                        Card::Description {
                            "View your key metrics and recent project activity. Track progress across all your active projects."
                        }
                    }
                    Card::Content {
                        class: "text-sm text-muted-foreground",
                        "You have 12 active projects and 3 pending tasks."
                    }
                }
            }
            Tabs::Content {
                value: "analytics",
                Card::Root {
                    Card::Header {
                        Card::Title { "Analytics" }
                        Card::Description {
                            "Track performance and user engagement metrics. Monitor trends and identify growth opportunities."
                        }
                    }
                    Card::Content {
                        class: "text-sm text-muted-foreground",
                        "Page views are up 25% compared to last month."
                    }
                }
            }
            Tabs::Content {
                value: "reports",
                Card::Root {
                    Card::Header {
                        Card::Title { "Reports" }
                        Card::Description {
                            "Generate and download your detailed reports. Export data in multiple formats for analysis."
                        }
                    }
                    Card::Content {
                        class: "text-sm text-muted-foreground",
                        "You have 5 reports ready and available to export."
                    }
                }
            }
            Tabs::Content {
                value: "settings",
                Card::Root {
                    Card::Header {
                        Card::Title { "Settings" }
                        Card::Description {
                            "Manage your account preferences and options. Customize your experience to fit your needs."
                        }
                    }
                    Card::Content {
                        class: "text-sm text-muted-foreground",
                        "Configure notifications, security, and themes."
                    }
                }
            }
        }
    }
}
