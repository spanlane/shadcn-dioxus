use dioxus::prelude::*;
use dioxus_icons::lucide::{Calculator, Calendar, CreditCard, Settings, Smile, User};
use shadcn_dioxus::{Button, ButtonVariant, Command, Kbd};

#[component]
pub fn CommandDialogDemo() -> Element {
    let mut open = use_signal(|| false);

    #[cfg(target_arch = "wasm32")]
    {
        use std::{cell::RefCell, rc::Rc};
        use wasm_bindgen::{JsCast, closure::Closure};

        let listener_slot = use_hook(|| {
            Rc::new(RefCell::new(
                None::<Closure<dyn FnMut(web_sys::KeyboardEvent)>>,
            ))
        });

        let register_slot = listener_slot.clone();
        use_effect(move || {
            if register_slot.borrow().is_some() {
                return;
            }
            let mut open_sig = open;
            let cb = Closure::wrap(Box::new(move |evt: web_sys::KeyboardEvent| {
                let key = evt.key();
                if (key == "j" || key == "J")
                    && (evt.meta_key() || evt.ctrl_key())
                    && !evt.alt_key()
                {
                    evt.prevent_default();
                    let next = !open_sig.try_peek().map(|v| *v).unwrap_or(false);
                    let _ = open_sig.try_write().map(|mut v| *v = next);
                }
            }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);

            if let Some(document) = web_sys::window().and_then(|w| w.document()) {
                let _ = document
                    .add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
            }
            *register_slot.borrow_mut() = Some(cb);
        });

        let cleanup_slot = listener_slot.clone();
        use_drop(move || {
            if let Some(cb) = cleanup_slot.borrow_mut().take() {
                if let Some(document) = web_sys::window().and_then(|w| w.document()) {
                    let _ = document.remove_event_listener_with_callback(
                        "keydown",
                        cb.as_ref().unchecked_ref(),
                    );
                }
            }
        });
    }

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            onkeydown: move |evt: KeyboardEvent| {
                if cfg!(not(target_arch = "wasm32")) {
                    let mods = evt.modifiers();
                    if (mods.meta() || mods.ctrl())
                        && !mods.alt()
                        && matches!(evt.key(), Key::Character(ref ch) if ch.eq_ignore_ascii_case("j"))
                    {
                        evt.prevent_default();
                        let next = !open();
                        open.set(next);
                    }
                }
            },
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_| open.set(true),
                "Open Command Dialog"
                Kbd::Root { class: "ms-2", "⌘J" }
            }
            Command::Dialog {
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                title: "Command Palette",
                description: "Search for a command to run...",
                Command::Root {
                    label: "Command Dialog",
                    Command::Input { placeholder: "Type a command or search..." }
                    Command::List {
                        Command::Empty { "No results found." }
                        Command::Group {
                            heading: "Suggestions",
                            Command::Item {
                                value: "calendar",
                                on_select: move |_: ()| open.set(false),
                                Calendar { class: "size-4", "aria-hidden": "true" }
                                span { "Calendar" }
                            }
                            Command::Item {
                                value: "search-emoji",
                                on_select: move |_: ()| open.set(false),
                                Smile { class: "size-4", "aria-hidden": "true" }
                                span { "Search Emoji" }
                            }
                            Command::Item {
                                value: "calculator",
                                on_select: move |_: ()| open.set(false),
                                Calculator { class: "size-4", "aria-hidden": "true" }
                                span { "Calculator" }
                            }
                        }
                        Command::Separator {}
                        Command::Group {
                            heading: "Settings",
                            Command::Item {
                                value: "profile",
                                on_select: move |_: ()| open.set(false),
                                User { class: "size-4", "aria-hidden": "true" }
                                span { "Profile" }
                                Command::Shortcut { "⌘P" }
                            }
                            Command::Item {
                                value: "billing",
                                on_select: move |_: ()| open.set(false),
                                CreditCard { class: "size-4", "aria-hidden": "true" }
                                span { "Billing" }
                                Command::Shortcut { "⌘B" }
                            }
                            Command::Item {
                                value: "settings",
                                on_select: move |_: ()| open.set(false),
                                Settings { class: "size-4", "aria-hidden": "true" }
                                span { "Settings" }
                                Command::Shortcut { "⌘S" }
                            }
                        }
                    }
                }
            }
        }
    }
}
