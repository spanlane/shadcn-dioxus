use dioxus::prelude::*;
use shadcn_dioxus::sonner::{ToastOptions, Toaster, toast};
use shadcn_dioxus::{Button, ButtonVariant};

#[component]
pub fn SonnerDemo() -> Element {
    rsx! {
        div {
            class: "flex flex-wrap items-center justify-center gap-2",
            Toaster {
                rich_colors: true,
                close_button: true,
            }
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_evt: MouseEvent| {
                    let _ = toast::message(
                        "Event has been created",
                        Some(ToastOptions {
                            description: Some("Sunday, December 03, 2026 at 9:00 AM".to_string()),
                            ..Default::default()
                        }),
                    );
                },
                "Default"
            }
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_evt: MouseEvent| {
                    let _ = toast::success(
                        "Profile saved",
                        Some(ToastOptions {
                            description: Some("Your workspace settings were updated.".to_string()),
                            ..Default::default()
                        }),
                    );
                },
                "Success"
            }
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_evt: MouseEvent| {
                    let _ = toast::info(
                        "New version available",
                        Some(ToastOptions {
                            description: Some("Refresh the page to apply updates.".to_string()),
                            ..Default::default()
                        }),
                    );
                },
                "Info"
            }
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_evt: MouseEvent| {
                    let _ = toast::warning(
                        "Storage almost full",
                        Some(ToastOptions {
                            description: Some("You have used 90% of your quota.".to_string()),
                            ..Default::default()
                        }),
                    );
                },
                "Warning"
            }
            Button {
                variant: ButtonVariant::Destructive,
                on_click: move |_evt: MouseEvent| {
                    let _ = toast::error(
                        "Failed to deploy",
                        Some(ToastOptions {
                            description: Some("Check the build logs and try again.".to_string()),
                            ..Default::default()
                        }),
                    );
                },
                "Error"
            }
        }
    }
}
