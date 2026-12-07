use dioxus::prelude::*;
use dioxus_icons::lucide::{
    ArrowUp, Globe, Image, MessageCircleDashed, Paperclip, Plus, RotateCw, Telescope,
};
use monoxus::foundation::compose::merge_props;
use shadcn_dioxus::{
    Bubble, BubbleContent, BubbleVariant, Button, ButtonSize, ButtonType, ButtonVariant, Card,
    CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, DropdownMenu,
    DropdownMenuAlign, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator,
    DropdownMenuSide, DropdownMenuTrigger, Empty, EmptyDescription, EmptyHeader, EmptyMedia,
    EmptyMediaVariant, EmptyTitle, InputGroup, InputGroupAddon, InputGroupAddonAlign,
    InputGroupButton, InputGroupButtonSize, Message, MessageAlign, MessageContent, MessageScroller,
    MessageScrollerButton, MessageScrollerContent, MessageScrollerItem, MessageScrollerProvider,
    MessageScrollerViewport, Tooltip, TooltipContent, TooltipTrigger,
};

#[cfg(target_arch = "wasm32")]
const SUBMIT_DELAY_MS: i32 = 1000;
#[cfg(target_arch = "wasm32")]
const STREAM_CHUNK_DELAY_MS: i32 = 20;

struct ScriptedTurn {
    user: &'static str,
    assistant: &'static str,
}

const SCRIPTED_TURNS: [ScriptedTurn; 4] = [
    ScriptedTurn {
        user: "I'm building a chat for our app and the scroll behavior is driving me nuts. Every time the AI streams a reply, the whole thread jumps around.",
        assistant: "That's the classic streaming scroll problem. Wrap your message list in `MessageScroller` and turn on `autoScroll` — the viewport pins to the bottom as tokens arrive, so users always see the latest text land in place.\n\nThe important part: it only auto-scrolls while the reader is already at the bottom. The moment they scroll up to read something earlier, auto-scroll backs off and their position is preserved. You get smooth streaming without fighting the user's intent.",
    },
    ScriptedTurn {
        user: "Okay, but when someone sends a new message the view still feels jarring — like the whole conversation reloads from the top.",
        assistant: "MessageScrollerItem fixes that with turn anchoring. Set `scrollAnchor` on the turn that should settle near the top instead of blindly snapping to the document bottom.\n\nIt also leaves a small peek of the previous exchange visible above the anchor, so context isn't lost. The reply starts in view without that disorienting jump you get from a plain overflow container.",
    },
    ScriptedTurn {
        user: "And if they've scrolled up to re-read an older answer? I don't want to yank them back down.",
        assistant: "You won't. Auto-scroll only runs when the viewport is already pinned to the bottom, so scrolling up is a deliberate opt-out — their place in the thread stays put even as new tokens keep arriving below.\n\nWhen there is content they haven't seen yet, `MessageScrollerButton` appears at the bottom of the viewport. One tap jumps them back to the newest message and re-engages auto-scroll. Same pattern as Slack or iMessage: quiet when you're caught up, helpful when you're not.",
    },
    ScriptedTurn {
        user: "Last one — does this work with assistive tech?",
        assistant: "`MessageScrollerContent` sets `role=\"log\"` and `aria-relevant=\"additions\"` by default, so screen readers announce new messages as they stream in.\n\nThe scroll button is a real `<button>` with an sr-only label, and it's removed from the tab order when you're already at the bottom — no ghost focus stops.",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChatStatus {
    Ready,
    Submitted,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Streaming,
}

impl ChatStatus {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Submitted => "submitted",
            Self::Streaming => "streaming",
        }
    }

    const fn is_busy(self) -> bool {
        matches!(self, Self::Submitted | Self::Streaming)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ChatMessage {
    id: String,
    is_user: bool,
    text: String,
}

/// Splits text into streaming word chunks matching `/\S+\s*/g`, preserving trailing
/// whitespace (including `\n\n` paragraph breaks) on each chunk.
pub fn split_stream_chunks(text: &str) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut iter = text.char_indices().peekable();
    while let Some(&(start, ch)) = iter.peek() {
        if ch.is_whitespace() {
            iter.next();
            continue;
        }
        while let Some(&(_, c)) = iter.peek() {
            if c.is_whitespace() {
                break;
            }
            iter.next();
        }
        while let Some(&(_, c)) = iter.peek() {
            if !c.is_whitespace() {
                break;
            }
            iter.next();
        }
        let end = iter.peek().map_or(text.len(), |&(idx, _)| idx);
        chunks.push(text[start..end].to_string());
    }
    chunks
}

#[cfg(target_arch = "wasm32")]
fn schedule_stream_chunk(
    mut messages: Signal<Vec<ChatMessage>>,
    mut status: Signal<ChatStatus>,
    generation: Signal<u64>,
    target_generation: u64,
    assistant_id: String,
    chunks: Vec<String>,
    index: usize,
) {
    use wasm_bindgen::{JsCast, closure::Closure};

    if index >= chunks.len() {
        if generation
            .try_read()
            .is_ok_and(|g| *g == target_generation)
        {
            let _ = status.try_write().map(|mut s| *s = ChatStatus::Ready);
        }
        return;
    }

    if let Some(window) = web_sys::window() {
        let cb = Closure::once_into_js(move || {
            if !generation
                .try_read()
                .is_ok_and(|g| *g == target_generation)
            {
                return;
            }
            let _ = messages.try_write().map(|mut list| {
                if let Some(last) = list.last_mut()
                    && last.id == assistant_id
                {
                    last.text.push_str(&chunks[index]);
                }
            });
            schedule_stream_chunk(
                messages,
                status,
                generation,
                target_generation,
                assistant_id,
                chunks,
                index + 1,
            );
        });
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            STREAM_CHUNK_DELAY_MS,
        );
    }
}

fn schedule_reply_stream(
    messages: Signal<Vec<ChatMessage>>,
    status: Signal<ChatStatus>,
    generation: Signal<u64>,
    target_generation: u64,
    assistant_id: String,
    assistant_text: &'static str,
) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::{JsCast, closure::Closure};

        if let Some(window) = web_sys::window() {
            let mut messages_sig = messages;
            let mut status_sig = status;
            let cb = Closure::once_into_js(move || {
                if !generation
                    .try_read()
                    .is_ok_and(|g| *g == target_generation)
                {
                    return;
                }
                let _ = status_sig
                    .try_write()
                    .map(|mut s| *s = ChatStatus::Streaming);
                let _ = messages_sig.try_write().map(|mut list| {
                    list.push(ChatMessage {
                        id: assistant_id.clone(),
                        is_user: false,
                        text: String::new(),
                    });
                });
                let chunks = split_stream_chunks(assistant_text);
                schedule_stream_chunk(
                    messages_sig,
                    status_sig,
                    generation,
                    target_generation,
                    assistant_id,
                    chunks,
                    0,
                );
            });
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                SUBMIT_DELAY_MS,
            );
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (
            messages,
            status,
            generation,
            target_generation,
            assistant_id,
            assistant_text,
        );
    }
}

#[component]
pub fn MessageScrollerDemo() -> Element {
    let mut messages = use_signal(Vec::<ChatMessage>::new);
    let mut turn_index = use_signal(|| 0usize);
    let mut status = use_signal(|| ChatStatus::Ready);
    let mut generation = use_signal(|| 0u64);

    use_drop(move || {
        let _ = generation
            .try_write()
            .map(|mut g| *g = g.wrapping_add(1));
    });

    let current_status = status();
    let is_busy = current_status.is_busy();
    let next_message = SCRIPTED_TURNS.get(turn_index()).map(|turn| turn.user);
    let current_messages = messages();

    rsx! {
        MessageScrollerProvider {
            div { class: "relative flex flex-col gap-4",
                Card { class: "mx-auto h-140 w-full max-w-sm gap-0",
                    CardHeader {
                        class: "gap-1 border-b",
                        has_action: true,
                        has_description: true,
                        CardTitle { "New Chat" }
                        CardDescription { "How can I help you today?" }
                        CardAction {
                            Tooltip {
                                TooltipTrigger {
                                    child: move |attrs| {
                                        let merged = merge_props(
                                            attrs,
                                            vec![Attribute::new(
                                                "aria-label",
                                                "Reset conversation",
                                                None,
                                                false,
                                            )],
                                        );
                                        rsx! {
                                            Button {
                                                variant: ButtonVariant::Outline,
                                                size: ButtonSize::Icon,
                                                disabled: is_busy,
                                                attributes: merged,
                                                on_click: move |_| {
                                                    let next_gen = generation.peek().wrapping_add(1);
                                                    generation.set(next_gen);
                                                    messages.set(Vec::new());
                                                    turn_index.set(0);
                                                    status.set(ChatStatus::Ready);
                                                },
                                                RotateCw {}
                                            }
                                        }
                                    },
                                }
                                TooltipContent {
                                    p { "Reset" }
                                }
                            }
                        }
                    }
                    CardContent { class: "flex-1 overflow-hidden p-0",
                        if current_messages.is_empty() {
                            Empty { class: "h-full",
                                EmptyHeader {
                                    EmptyMedia { variant: EmptyMediaVariant::Icon,
                                        MessageCircleDashed {}
                                    }
                                    EmptyTitle { "Morning, shadcn!" }
                                    EmptyDescription {
                                        "What are we working on today? Press send to start a new conversation"
                                    }
                                }
                            }
                        } else {
                            MessageScroller {
                                MessageScrollerViewport {
                                    MessageScrollerContent {
                                        class: "p-(--card-spacing)",
                                        "aria-busy": if is_busy { "true" } else { "false" },
                                        for msg in current_messages {
                                            MessageScrollerItem {
                                                key: "{msg.id}",
                                                message_id: msg.id.clone(),
                                                scroll_anchor: msg.is_user,
                                                Message {
                                                    align: if msg.is_user { MessageAlign::End } else { MessageAlign::Start },
                                                    ghost_bubble: !msg.is_user,
                                                    MessageContent {
                                                        Bubble {
                                                            variant: if msg.is_user { BubbleVariant::Muted } else { BubbleVariant::Ghost },
                                                            BubbleContent { class: "space-y-2",
                                                                for (p_idx, paragraph) in msg
                                                                    .text
                                                                    .split("\n\n")
                                                                    .map(str::trim)
                                                                    .filter(|p| !p.is_empty())
                                                                    .enumerate()
                                                                {
                                                                    p {
                                                                        key: "{msg.id}-{p_idx}",
                                                                        class: "whitespace-pre-wrap",
                                                                        "{paragraph}"
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                MessageScrollerButton {}
                            }
                        }
                    }
                    CardFooter { class: "flex-col gap-2",
                        form {
                            class: "w-full",
                            onsubmit: move |evt: FormEvent| {
                                evt.prevent_default();
                                if status.peek().is_busy() {
                                    return;
                                }
                                let idx = *turn_index.peek();
                                let Some(turn) = SCRIPTED_TURNS.get(idx) else {
                                    return;
                                };
                                messages.write().push(ChatMessage {
                                    id: format!("turn-{idx}-user"),
                                    is_user: true,
                                    text: turn.user.to_string(),
                                });
                                turn_index.set(idx + 1);
                                status.set(ChatStatus::Submitted);
                                let next_gen = generation.peek().wrapping_add(1);
                                generation.set(next_gen);
                                schedule_reply_stream(
                                    messages,
                                    status,
                                    generation,
                                    next_gen,
                                    format!("turn-{idx}-assistant"),
                                    turn.assistant,
                                );
                            },
                            InputGroup { has_block_addon: true,
                                div { class: "h-14 w-full px-3 py-2.5",
                                    span {
                                        class: "line-clamp-2 opacity-60 data-[status=ready]:opacity-100",
                                        "data-status": current_status.as_str(),
                                        if let Some(preview) = next_message {
                                            "{preview}"
                                        } else {
                                            span { class: "text-muted-foreground",
                                                "No messages queued. Reset the conversation."
                                            }
                                        }
                                    }
                                }
                                InputGroupAddon {
                                    align: InputGroupAddonAlign::BlockEnd,
                                    class: "pt-1",
                                    DropdownMenu {
                                        DropdownMenuTrigger {
                                            child: move |attrs| {
                                                let merged = merge_props(
                                                    attrs,
                                                    vec![Attribute::new(
                                                        "aria-label",
                                                        "Add files",
                                                        None,
                                                        false,
                                                    )],
                                                );
                                                rsx! {
                                                    InputGroupButton {
                                                        r#type: ButtonType::Button,
                                                        size: InputGroupButtonSize::IconSm,
                                                        variant: ButtonVariant::Outline,
                                                        attributes: merged,
                                                        Plus {}
                                                    }
                                                }
                                            },
                                        }
                                        DropdownMenuContent {
                                            align: DropdownMenuAlign::Start,
                                            side: Some(DropdownMenuSide::Top),
                                            class: "w-44",
                                            DropdownMenuItem {
                                                Paperclip {}
                                                "Add Photos & Files"
                                            }
                                            DropdownMenuSeparator {}
                                            DropdownMenuItem {
                                                Image {}
                                                "Create Image"
                                            }
                                            DropdownMenuItem {
                                                Telescope {}
                                                "Deep Research"
                                            }
                                            DropdownMenuItem {
                                                Globe {}
                                                "Web Search"
                                            }
                                        }
                                    }
                                    InputGroupButton {
                                        r#type: ButtonType::Submit,
                                        variant: ButtonVariant::Default,
                                        size: InputGroupButtonSize::IconSm,
                                        disabled: next_message.is_none() || is_busy,
                                        class: "ml-auto",
                                        ArrowUp {}
                                        span { class: "sr-only", "Send" }
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "px-0.5 text-center text-xs text-muted-foreground",
                    "Demo is read only. Press send to send messages."
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_stream_chunks_handles_empty_and_whitespace() {
        assert!(split_stream_chunks("").is_empty());
        assert!(split_stream_chunks("   \n\t  ").is_empty());
    }

    #[test]
    fn split_stream_chunks_preserves_trailing_whitespace_and_paragraph_breaks() {
        let chunks = split_stream_chunks("Hello world.\n\nSecond paragraph");
        assert_eq!(chunks, vec!["Hello ", "world.\n\n", "Second ", "paragraph"]);
    }

    #[test]
    fn split_stream_chunks_round_trips_all_scripted_turns() {
        for turn in SCRIPTED_TURNS {
            let chunks = split_stream_chunks(turn.assistant);
            assert!(!chunks.is_empty());
            assert_eq!(chunks.concat(), turn.assistant);
            assert!(chunks.iter().any(|c| c.contains("\n\n")));
        }
    }
}
