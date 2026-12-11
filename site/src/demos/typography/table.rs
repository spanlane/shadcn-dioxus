use dioxus::prelude::*;

#[component]
pub fn TypographyTable() -> Element {
    rsx! {
        div {
            class: "my-6 w-full overflow-y-auto",
            table {
                class: "w-full",
                thead {
                    tr {
                        class: "m-0 border-t p-0 even:bg-muted",
                        th {
                            class: "border px-4 py-2 text-start font-bold [&[align=center]]:text-center [&[align=right]]:text-end",
                            "King's Treasury"
                        }
                        th {
                            class: "border px-4 py-2 text-start font-bold [&[align=center]]:text-center [&[align=right]]:text-end",
                            "People's happiness"
                        }
                    }
                }
                tbody {
                    tr {
                        class: "m-0 border-t p-0 even:bg-muted",
                        td {
                            class: "border px-4 py-2 text-start [&[align=center]]:text-center [&[align=right]]:text-end",
                            "Empty"
                        }
                        td {
                            class: "border px-4 py-2 text-start [&[align=center]]:text-center [&[align=right]]:text-end",
                            "Overflowing"
                        }
                    }
                    tr {
                        class: "m-0 border-t p-0 even:bg-muted",
                        td {
                            class: "border px-4 py-2 text-start [&[align=center]]:text-center [&[align=right]]:text-end",
                            "Modest"
                        }
                        td {
                            class: "border px-4 py-2 text-start [&[align=center]]:text-center [&[align=right]]:text-end",
                            "Satisfied"
                        }
                    }
                    tr {
                        class: "m-0 border-t p-0 even:bg-muted",
                        td {
                            class: "border px-4 py-2 text-start [&[align=center]]:text-center [&[align=right]]:text-end",
                            "Full"
                        }
                        td {
                            class: "border px-4 py-2 text-start [&[align=center]]:text-center [&[align=right]]:text-end",
                            "Ecstatic"
                        }
                    }
                }
            }
        }
    }
}
