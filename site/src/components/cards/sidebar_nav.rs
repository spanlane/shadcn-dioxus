use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Activity, ArrowLeftRight, Bell, BookOpen, Calendar, ChartBar, ChartColumn, ChartPie,
    CircleQuestionMark, CreditCard, FileText, Globe, Landmark, MessageSquare, Palette, Shield,
    Target, TrendingUp, User, Wallet,
};
use shadcn_dioxus::{
    Card, Sidebar, SidebarCollapsible, SidebarContent, SidebarGroup, SidebarGroupContent,
    SidebarGroupLabel, SidebarMenu, SidebarMenuButton, SidebarMenuItem, SidebarProvider, cn,
};

#[component]
fn SidebarSection(
    #[props(into)] label: String,
    #[props(default, into)] class: Option<String>,
    children: Element,
) -> Element {
    let card_class = cn([
        "w-full overflow-hidden rounded-3xl py-0",
        class.as_deref().unwrap_or(""),
    ]);

    rsx! {
        Card { class: card_class,
            Sidebar {
                collapsible: SidebarCollapsible::None,
                class: "w-full bg-transparent",
                SidebarContent { class: "gap-0 overflow-hidden",
                    SidebarGroup {
                        SidebarGroupLabel { "{label}" }
                        SidebarGroupContent {
                            SidebarMenu { class: "gap-1",
                                {children}
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn CardsSidebarNav() -> Element {
    rsx! {
        SidebarProvider { class: "min-h-0",
            div { class: "grid w-full grid-cols-2 gap-4 xl:gap-6",
                SidebarSection {
                    label: "Overview",
                    class: "xl:col-start-1 xl:row-start-2",
                    SidebarMenuItem {
                        SidebarMenuButton { is_active: true,
                            ChartBar {}
                            "Analytics"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton {
                            ArrowLeftRight {}
                            "Transactions"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton {
                            TrendingUp {}
                            "Investments"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton {
                            Landmark {}
                            "Accounts"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton {
                            ChartPie {}
                            "Spending"
                        }
                    }
                }

                SidebarSection {
                    label: "Planning",
                    class: "xl:col-start-1 xl:row-start-1",
                    SidebarMenuItem {
                        SidebarMenuButton {
                            FileText {}
                            "Documents"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton {
                            Wallet {}
                            "Budget"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton {
                            ChartColumn {}
                            "Reports"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton {
                            Target {}
                            "Goals"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton {
                            Calendar {}
                            "Calendar"
                        }
                    }
                }

                SidebarSection {
                    label: "Support",
                    class: "flex xl:col-start-2 xl:row-start-1",
                    SidebarMenuItem {
                        SidebarMenuButton {
                            CircleQuestionMark {}
                            "Help Center"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton {
                            BookOpen {}
                            "Docs"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton {
                            MessageSquare {}
                            "Contact Us"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton {
                            Activity {}
                            "Status"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton {
                            Globe {}
                            "Community"
                        }
                    }
                }

                SidebarSection {
                    label: "Account",
                    class: "flex xl:col-start-2 xl:row-start-2",
                    SidebarMenuItem {
                        SidebarMenuButton {
                            User {}
                            "Profile"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton { is_active: true,
                            CreditCard {}
                            "Billing"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton {
                            Bell {}
                            "Notifications"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton {
                            Shield {}
                            "Security"
                        }
                    }
                    SidebarMenuItem {
                        SidebarMenuButton {
                            Palette {}
                            "Appearance"
                        }
                    }
                }
            }
        }
    }
}
