use dioxus::prelude::*;

pub mod account_access;
pub mod analytics_card;
pub mod claimable_balance;
pub mod contribution_history;
pub mod dividend_income;
pub mod empty_distribute_track;
pub mod message_scroller_demo;
pub mod new_milestone;
pub mod notification_settings;
pub mod payments;
pub mod payout_threshold;
pub mod power_usage;
pub mod qr_connect;
pub mod savings_targets;
pub mod sidebar_nav;
pub mod ui_elements;

use self::{
    account_access::AccountAccess, analytics_card::AnalyticsCard,
    claimable_balance::ClaimableBalance, contribution_history::ContributionHistory,
    dividend_income::DividendIncome, empty_distribute_track::EmptyDistributeTrack,
    message_scroller_demo::MessageScrollerDemo, new_milestone::NewMilestone,
    notification_settings::NotificationSettings, payments::Payments,
    payout_threshold::PayoutThreshold, power_usage::PowerUsage, qr_connect::QrConnect,
    savings_targets::SavingsTargets, sidebar_nav::CardsSidebarNav, ui_elements::UIElements,
};

/// 5-column interactive card showcase grid rendered on the landing page.
#[component]
pub fn CardsDemo() -> Element {
    rsx! {
        div {
            "data-slot": "demo",
            class: "theme-neutral relative flex w-full max-w-none flex-col gap-(--gap) overflow-hidden bg-muted p-4 pb-0! [--gap:--spacing(6)] md:p-6 lg:p-6 lg:[--gap:--spacing(6)] min-[1900px]:p-12 min-[1900px]:[--gap:--spacing(10)]! 3xl:[--gap:--spacing(8)] dark:bg-background",
            div {
                class: "relative z-10 mx-auto grid w-full grid-cols-1 gap-(--gap) **:data-[slot=card]:w-full md:max-w-3xl md:grid-cols-2 lg:max-w-none lg:grid-cols-3 xl:max-w-[1600px] min-[1400px]:grid-cols-4! 2xl:max-w-[1900px] min-[1900px]:grid-cols-5!",
                div {
                    class: "flex flex-col items-start gap-(--gap)",
                    UIElements {}
                    CardsSidebarNav {}
                    SavingsTargets {}
                }
                div {
                    class: "hidden flex-col gap-(--gap) lg:flex",
                    ContributionHistory {}
                    ClaimableBalance {}
                    DividendIncome {}
                }
                div {
                    class: "hidden flex-col gap-(--gap) min-[1400px]:flex",
                    NewMilestone {}
                    PayoutThreshold {}
                    AccountAccess {}
                }
                div {
                    class: "hidden flex-col gap-(--gap) md:flex",
                    QrConnect {}
                    div {
                        class: "**:[.text-center.text-xs]:hidden",
                        MessageScrollerDemo {}
                    }
                    Payments {}
                }
                div {
                    class: "hidden flex-col gap-(--gap) min-[1900px]:flex",
                    EmptyDistributeTrack {}
                    AnalyticsCard {}
                    NotificationSettings {}
                    PowerUsage {}
                }
            }
            div {
                class: "pointer-events-none absolute inset-x-0 top-0 z-1 h-120 bg-linear-to-b from-background via-muted to-transparent dark:hidden",
            }
            div {
                class: "pointer-events-none absolute inset-x-0 bottom-0 z-20 h-48 bg-linear-to-t from-background via-muted/80 to-transparent lg:h-80 xl:h-64 dark:via-background/80",
            }
        }
    }
}
