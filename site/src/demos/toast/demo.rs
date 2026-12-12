use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use shadcn_dioxus::toast::toast;
use shadcn_dioxus::{Button, ButtonVariant, ToastActionData, ToastId, ToastOptions};

#[component]
pub fn ToastDemo() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            on_click: move |_| {
                let id_cell: Rc<Cell<Option<ToastId>>> = Rc::new(Cell::new(None));
                let id_for_close = id_cell.clone();
                let id = toast().add(
                    "Event created",
                    Some(ToastOptions {
                        description: Some("Sunday, December 3 at 9:00 AM".to_string()),
                        action: Some(
                            ToastActionData::new("Undo", "Undo event creation").with_handler(
                                move || {
                                    if let Some(tid) = id_for_close.get() {
                                        toast().close(Some(tid));
                                    }
                                },
                            ),
                        ),
                        ..Default::default()
                    }),
                );
                id_cell.set(Some(id));
            },
            "Show Toast"
        }
    }
}
