use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, MessageScroller, MessageScrollerButton,
    MessageScrollerContent, MessageScrollerItem, MessageScrollerProvider, MessageScrollerViewport,
};

#[component]
pub fn MessageScrollerDemo() -> Element {
    let mut messages = use_signal(|| {
        vec![
            (1usize, "System: Session initialized for transcript review.".to_string()),
            (2usize, "Alice: Can we verify the auto-scroll threshold?".to_string()),
            (3usize, "Bob: Scrolling up pauses pinning and shows the jump button.".to_string()),
            (4usize, "Alice: Clicking the floating button returns to the latest entry.".to_string()),
            (5usize, "Bob: Prepending older history preserves the current anchor.".to_string()),
            (6usize, "Alice: Append another message below to test live updates.".to_string()),
        ]
    });

    rsx! {
        MessageScrollerProvider {
            div {
                class: "flex w-full max-w-md flex-col gap-3",
                div {
                    class: "flex items-center justify-between",
                    span {
                        class: "text-sm font-medium",
                        "Transcript ({messages.read().len()} messages)"
                    }
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        on_click: move |_| {
                            let next_id = messages.read().len() + 1;
                            messages.write().push((
                                next_id,
                                format!("Update #{next_id}: Appended message to the transcript."),
                            ));
                        },
                        "Add Message"
                    }
                }
                MessageScroller {
                    class: "h-64 rounded-lg border bg-card",
                    auto_scroll: true,
                    MessageScrollerViewport {
                        MessageScrollerContent {
                            class: "gap-2 p-4",
                            for (id, text) in messages.read().iter() {
                                MessageScrollerItem {
                                    key: "{id}",
                                    message_id: format!("msg-{id}"),
                                    div {
                                        class: "rounded-md border bg-muted/40 px-3 py-2 text-sm",
                                        "{text}"
                                    }
                                }
                            }
                        }
                    }
                    MessageScrollerButton {}
                }
            }
        }
    }
}
