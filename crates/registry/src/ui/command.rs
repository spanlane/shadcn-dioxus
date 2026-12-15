//! Command palette components wrapping `monoxus::command` and `Dialog`.

use dioxus::prelude::*;
use monoxus::command::CommandFilterCallback;
use monoxus::foundation::compose::merge_props;
use monoxus::foundation::overlay::PortalHost;

use crate::ui::dialog::{Dialog as UiDialog, DialogContent, DialogDescription, DialogHeader, DialogTitle};
use crate::ui::input_group::{InputGroup, InputGroupAddon, InputGroupContext};

const COMMAND_BASE_CLASS: &str = "cn-command flex size-full flex-col overflow-hidden";
const COMMAND_DIALOG_CLASS: &str = "cn-command-dialog top-1/3 translate-y-0 overflow-hidden p-0";
const COMMAND_INPUT_WRAPPER_CLASS: &str = "cn-command-input-wrapper";
const COMMAND_INPUT_GROUP_CLASS: &str = "cn-command-input-group";
const COMMAND_INPUT_ICON_CLASS: &str = "cn-command-input-icon";
const COMMAND_INPUT_BASE_CLASS: &str =
    "cn-command-input outline-hidden disabled:cursor-not-allowed disabled:opacity-50";
const COMMAND_LIST_BASE_CLASS: &str = "cn-command-list overflow-x-hidden overflow-y-auto";
const COMMAND_EMPTY_BASE_CLASS: &str = "cn-command-empty";
const COMMAND_GROUP_BASE_CLASS: &str = "cn-command-group [&_[data-command-group-heading]]:text-muted-foreground [&_[data-command-group-heading]]:px-2 [&_[data-command-group-heading]]:py-1.5 [&_[data-command-group-heading]]:text-xs [&_[data-command-group-heading]]:font-medium";
const COMMAND_SEPARATOR_BASE_CLASS: &str = "cn-command-separator";
const COMMAND_ITEM_BASE_CLASS: &str = "cn-command-item group/command-item data-disabled:pointer-events-none data-disabled:opacity-50 data-selected:bg-muted data-selected:text-foreground [&_svg]:pointer-events-none [&_svg]:shrink-0";
const COMMAND_ITEM_CHECK_BASE_CLASS: &str =
    "cn-command-item-indicator ms-auto group-has-data-[slot=command-shortcut]/command-item:hidden";
const COMMAND_SHORTCUT_BASE_CLASS: &str = "cn-command-shortcut";

/// Properties for [`Command`].
#[derive(Clone, PartialEq, Props)]
pub struct CommandProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<String>>,
    #[props(default, into)]
    pub label: String,
    #[props(default = true)]
    pub should_filter: bool,
    #[props(default)]
    pub filter: Option<CommandFilterCallback>,
    #[props(default = false)]
    pub loop_focus: bool,
    #[props(default = true)]
    pub vim_bindings: bool,
    #[props(default = false)]
    pub disable_pointer_selection: bool,
    #[props(default = false)]
    pub disable_initial_scroll: bool,
    #[props(default)]
    pub columns: Option<usize>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Root command palette container wrapping `monoxus::command::CommandRoot`.
#[component]
pub fn Command(props: CommandProps) -> Element {
    let merged_class = crate::utils::cn2(COMMAND_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "command", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::command::CommandRoot {
            id: props.id,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            label: props.label,
            should_filter: props.should_filter,
            filter: props.filter,
            loop_focus: props.loop_focus,
            vim_bindings: props.vim_bindings,
            disable_pointer_selection: props.disable_pointer_selection,
            disable_initial_scroll: props.disable_initial_scroll,
            columns: props.columns,
            class: merged_class,
            style: props.style,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`CommandDialog`].
#[derive(Clone, PartialEq, Props)]
pub struct CommandDialogProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default = "Command Palette".to_string(), into)]
    pub title: String,
    #[props(default = "Search for a command to run...".to_string(), into)]
    pub description: String,
    #[props(default = false)]
    pub show_close_button: bool,
    #[props(default)]
    pub portal_host: Option<PortalHost>,
    #[props(default = false)]
    pub portal_disabled: bool,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Modal command palette dialog composing [`Dialog`] with screen-reader header metadata.
#[component]
pub fn CommandDialog(props: CommandDialogProps) -> Element {
    let merged_class = crate::utils::cn2(COMMAND_DIALOG_CLASS, props.class.as_deref());

    rsx! {
        UiDialog {
            id: props.id,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            DialogContent {
                class: merged_class,
                show_close_button: props.show_close_button,
                portal_host: props.portal_host,
                portal_disabled: props.portal_disabled,
                attributes: props.attributes,
                DialogHeader {
                    class: "sr-only",
                    DialogTitle { "{props.title}" }
                    DialogDescription { "{props.description}" }
                }
                {props.children}
            }
        }
    }
}

/// Properties for [`CommandInput`].
#[derive(Clone, PartialEq, Props)]
pub struct CommandInputProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<String>>,
    #[props(default, into)]
    pub placeholder: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub auto_focus: bool,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_input: Option<EventHandler<FormEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[component]
fn CommandInputControl(props: CommandInputProps) -> Element {
    let input_group = try_use_context::<InputGroupContext>();
    let merged_class = crate::utils::cn2(COMMAND_INPUT_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "command-input", None, false)],
        props.attributes,
    );
    let user_on_mounted = props.on_mounted;
    let on_mounted = EventHandler::new(move |evt: MountedEvent| {
        if let Some(mut ctx) = input_group {
            ctx.control.set(Some(evt.data()));
        }
        if let Some(handler) = user_on_mounted {
            handler.call(evt);
        }
    });

    rsx! {
        monoxus::command::CommandInput {
            id: props.id,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            placeholder: props.placeholder,
            disabled: props.disabled,
            auto_focus: props.auto_focus,
            class: merged_class,
            style: props.style,
            on_input: props.on_input,
            on_mounted: Some(on_mounted),
            child: props.child,
            attributes: attributes,
        }
    }
}

/// Search input with leading search icon inside an [`InputGroup`].
#[component]
pub fn CommandInput(props: CommandInputProps) -> Element {
    rsx! {
        div {
            "data-slot": "command-input-wrapper",
            class: COMMAND_INPUT_WRAPPER_CLASS,
            InputGroup {
                class: COMMAND_INPUT_GROUP_CLASS,
                CommandInputControl {
                    id: props.id,
                    value: props.value,
                    default_value: props.default_value,
                    on_value_change: props.on_value_change,
                    placeholder: props.placeholder,
                    disabled: props.disabled,
                    auto_focus: props.auto_focus,
                    class: props.class,
                    style: props.style,
                    on_input: props.on_input,
                    on_mounted: props.on_mounted,
                    child: props.child,
                    attributes: props.attributes,
                }
                InputGroupAddon {
                    crate::icons::Search {
                        class: COMMAND_INPUT_ICON_CLASS,
                    }
                }
            }
        }
    }
}

/// Properties for [`CommandList`].
#[derive(Clone, PartialEq, Props)]
pub struct CommandListProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub aria_label: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Scrollable list container wrapping `monoxus::command::CommandList` and `CommandViewport`.
#[component]
pub fn CommandList(props: CommandListProps) -> Element {
    let merged_class = crate::utils::cn2(COMMAND_LIST_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "command-list", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::command::CommandList {
            id: props.id,
            aria_label: props.aria_label,
            class: merged_class,
            style: props.style,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            monoxus::command::CommandViewport {
                {props.children}
            }
        }
    }
}

/// Properties for [`CommandEmpty`].
#[derive(Clone, PartialEq, Props)]
pub struct CommandEmptyProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Empty-state message displayed when no command items match the search query.
#[component]
pub fn CommandEmpty(props: CommandEmptyProps) -> Element {
    let merged_class = crate::utils::cn2(COMMAND_EMPTY_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "command-empty", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::command::CommandEmpty {
            id: props.id,
            force_mount: props.force_mount,
            class: merged_class,
            style: props.style,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`CommandGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct CommandGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub value: Option<String>,
    /// Optional group heading rendered via `monoxus::command::CommandGroupHeading`.
    #[props(default, into)]
    pub heading: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Grouped section of related [`CommandItem`] entries with optional heading.
#[component]
pub fn CommandGroup(props: CommandGroupProps) -> Element {
    let merged_class = crate::utils::cn2(COMMAND_GROUP_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "command-group", None, false)],
        props.attributes,
    );
    let resolved_value = props.value.or_else(|| props.heading.clone());

    rsx! {
        monoxus::command::CommandGroup {
            id: props.id,
            value: resolved_value,
            force_mount: props.force_mount,
            class: merged_class,
            style: props.style,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            if let Some(heading) = props.heading {
                monoxus::command::CommandGroupHeading { "{heading}" }
            }
            monoxus::command::CommandGroupItems {
                {props.children}
            }
        }
    }
}

/// Properties for [`CommandSeparator`].
#[derive(Clone, PartialEq, Props)]
pub struct CommandSeparatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual divider between command groups.
#[component]
pub fn CommandSeparator(props: CommandSeparatorProps) -> Element {
    let merged_class = crate::utils::cn2(COMMAND_SEPARATOR_BASE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "command-separator",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::command::CommandSeparator {
            id: props.id,
            force_mount: props.force_mount,
            class: merged_class,
            style: props.style,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
        }
    }
}

/// Properties for [`CommandItem`].
#[derive(Clone, PartialEq, Props)]
pub struct CommandItemProps {
    #[props(into)]
    pub value: String,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub force_mount: bool,
    /// Marks the item as checked (`data-checked="true"`), revealing the trailing check icon.
    #[props(default = false)]
    pub checked: bool,
    #[props(default)]
    pub keywords: Vec<String>,
    #[props(default)]
    pub on_select: Option<EventHandler<()>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_pointer_move: Option<EventHandler<PointerEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Interactive command option with active/disabled styling and optional check indicator.
#[component]
pub fn CommandItem(props: CommandItemProps) -> Element {
    let merged_class = crate::utils::cn2(COMMAND_ITEM_BASE_CLASS, props.class.as_deref());
    let attr_checked = props.attributes.iter().any(|attr| {
        attr.name == "data-checked"
            && match &attr.value {
                dioxus::core::AttributeValue::Text(val) => val == "true",
                dioxus::core::AttributeValue::Bool(val) => *val,
                _ => false,
            }
    });
    let is_checked = props.checked || attr_checked;
    let mut base_attrs = vec![Attribute::new("data-slot", "command-item", None, false)];
    if is_checked {
        base_attrs.push(Attribute::new("data-checked", "true", None, false));
    }
    let attributes = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::command::CommandItem {
            value: props.value,
            id: props.id,
            disabled: props.disabled,
            force_mount: props.force_mount,
            keywords: props.keywords,
            on_select: props.on_select,
            class: merged_class,
            style: props.style,
            on_click: props.on_click,
            on_pointer_move: props.on_pointer_move,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
            if is_checked {
                crate::icons::Check {
                    class: COMMAND_ITEM_CHECK_BASE_CLASS,
                }
            }
        }
    }
}

/// Properties for [`CommandShortcut`].
#[derive(Clone, PartialEq, Props)]
pub struct CommandShortcutProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Right-aligned keyboard shortcut hint rendered inside a [`CommandItem`].
#[component]
pub fn CommandShortcut(props: CommandShortcutProps) -> Element {
    let merged_class = crate::utils::cn2(COMMAND_SHORTCUT_BASE_CLASS, props.class.as_deref());
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "command-shortcut", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        span {
            ..merged,
            {props.children}
        }
    }
}

pub use self::{
    Command as Root,
    CommandProps as RootProps,
    CommandDialog as Dialog,
    CommandDialogProps as DialogProps,
    CommandInput as Input,
    CommandInputProps as InputProps,
    CommandList as List,
    CommandListProps as ListProps,
    CommandEmpty as Empty,
    CommandEmptyProps as EmptyProps,
    CommandGroup as Group,
    CommandGroupProps as GroupProps,
    CommandSeparator as Separator,
    CommandSeparatorProps as SeparatorProps,
    CommandItem as Item,
    CommandItemProps as ItemProps,
    CommandShortcut as Shortcut,
    CommandShortcutProps as ShortcutProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_base_classes_include_structural_tokens() {
        let root_tokens: Vec<&str> = COMMAND_BASE_CLASS.split_whitespace().collect();
        assert!(root_tokens.contains(&"flex"));
        assert!(root_tokens.contains(&"size-full"));
        assert!(root_tokens.contains(&"flex-col"));
        assert!(root_tokens.contains(&"overflow-hidden"));

        let list_tokens: Vec<&str> = COMMAND_LIST_BASE_CLASS.split_whitespace().collect();
        assert!(list_tokens.contains(&"overflow-y-auto"));

        let item_tokens: Vec<&str> = COMMAND_ITEM_BASE_CLASS.split_whitespace().collect();
        assert!(item_tokens.contains(&"group/command-item"));
        assert!(item_tokens.contains(&"data-disabled:pointer-events-none"));
        assert!(item_tokens.contains(&"data-selected:bg-muted"));

        let group_tokens: Vec<&str> = COMMAND_GROUP_BASE_CLASS.split_whitespace().collect();
        assert!(group_tokens.contains(&"[&_[data-command-group-heading]]:text-muted-foreground"));
    }

    #[test]
    fn command_mounts_and_emits_data_slots_and_checked_state() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let root_attrs: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let item_attrs: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let root_capture = root_attrs.clone();
        let item_capture = item_attrs.clone();

        type AttrLog = Rc<RefCell<Vec<(String, String)>>>;
        let mut dom = VirtualDom::new_with_props(
            |(root_out, item_out): (AttrLog, AttrLog)| {
                rsx! {
                    Command {
                        label: "Command Menu",
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            let mut out = root_out.borrow_mut();
                            for attr in &attrs {
                                if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                    out.push((attr.name.to_string(), val.clone()));
                                }
                            }
                            rsx! { div { ..attrs } }
                        }),
                    }
                    Command {
                        label: "Palette",
                        CommandInput { placeholder: "Type a command..." }
                        CommandList {
                            CommandEmpty { "No results found." }
                            CommandGroup {
                                heading: "Suggestions",
                                CommandItem {
                                    value: "calendar",
                                    checked: true,
                                    child: Callback::new(move |attrs: Vec<Attribute>| {
                                        let mut out = item_out.borrow_mut();
                                        for attr in &attrs {
                                            if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                                out.push((attr.name.to_string(), val.clone()));
                                            }
                                        }
                                        rsx! { div { ..attrs } }
                                    }),
                                    "Calendar"
                                    CommandShortcut { "⌘C" }
                                }
                            }
                            CommandSeparator {}
                        }
                    }
                }
            },
            (root_capture, item_capture),
        );
        dom.rebuild_in_place();

        let r_attrs = root_attrs.borrow();
        assert!(
            r_attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "command"),
            "expected data-slot=command, got: {r_attrs:?}"
        );

        let i_attrs = item_attrs.borrow();
        assert!(
            i_attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "command-item"),
            "expected data-slot=command-item, got: {i_attrs:?}"
        );
        assert!(
            i_attrs
                .iter()
                .any(|(k, v)| k == "data-checked" && v == "true"),
            "expected data-checked=true, got: {i_attrs:?}"
        );
    }

    #[test]
    fn command_dialog_mounts_with_default_open() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                CommandDialog {
                    default_open: true,
                    portal_disabled: true,
                    Command {
                        CommandInput { placeholder: "Search..." }
                        CommandList {
                            CommandGroup {
                                heading: "Actions",
                                CommandItem { value: "open", "Open File" }
                            }
                        }
                    }
                }
            }
        });
        dom.rebuild_in_place();
    }

    #[test]
    fn command_item_unchecked_omits_check_svg_and_data_checked() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Command {
                    label: "Palette",
                    CommandList {
                        CommandGroup {
                            heading: "Suggestions",
                            CommandItem {
                                value: "calendar",
                                "Calendar"
                            }
                        }
                    }
                }
            }
        });
        let mutations = dom.rebuild_to_vec();

        let svg_count = mutations
            .edits
            .iter()
            .filter(
                |m| matches!(m, dioxus::core::Mutation::CreateElement { tag, .. } if tag == "svg"),
            )
            .count();
        assert_eq!(
            svg_count, 0,
            "unchecked CommandItem must render zero <svg> check icons"
        );

        let has_data_checked = mutations.edits.iter().any(|m| {
            matches!(
                m,
                dioxus::core::Mutation::SetAttribute { name, .. } if name == "data-checked"
            )
        });
        assert!(
            !has_data_checked,
            "unchecked CommandItem must not emit data-checked attribute"
        );
    }

    #[test]
    fn command_item_checked_renders_check_svg_and_data_checked_true() {
        let mut dom_prop = VirtualDom::new(|| {
            rsx! {
                Command {
                    label: "Palette",
                    CommandList {
                        CommandGroup {
                            heading: "Suggestions",
                            CommandItem {
                                value: "calendar",
                                checked: true,
                                "Calendar"
                            }
                        }
                    }
                }
            }
        });
        let prop_mutations = dom_prop.rebuild_to_vec();

        let prop_svg_count = prop_mutations
            .edits
            .iter()
            .filter(
                |m| matches!(m, dioxus::core::Mutation::CreateElement { tag, .. } if tag == "svg"),
            )
            .count();
        assert_eq!(
            prop_svg_count, 1,
            "checked=true CommandItem must render trailing Check <svg>"
        );
        assert!(
            prop_mutations.edits.iter().any(|m| matches!(
                m,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "data-checked" && val == "true"
            )),
            "checked=true CommandItem must emit data-checked=\"true\""
        );
        assert!(
            prop_mutations.edits.iter().any(|m| matches!(
                m,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "class" && val.contains("cn-command-item-indicator")
            )),
            "checked=true CommandItem must render cn-command-item-indicator class on Check icon"
        );

        let mut dom_attr = VirtualDom::new(|| {
            rsx! {
                Command {
                    label: "Palette",
                    CommandList {
                        CommandGroup {
                            heading: "Suggestions",
                            CommandItem {
                                value: "calendar",
                                "data-checked": "true",
                                "Calendar"
                            }
                        }
                    }
                }
            }
        });
        let attr_mutations = dom_attr.rebuild_to_vec();

        let attr_svg_count = attr_mutations
            .edits
            .iter()
            .filter(
                |m| matches!(m, dioxus::core::Mutation::CreateElement { tag, .. } if tag == "svg"),
            )
            .count();
        assert_eq!(
            attr_svg_count, 1,
            "data-checked=\"true\" CommandItem must render trailing Check <svg>"
        );
        assert!(
            attr_mutations.edits.iter().any(|m| matches!(
                m,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "data-checked" && val == "true"
            )),
            "data-checked=\"true\" CommandItem must emit data-checked=\"true\""
        );
    }

    #[test]
    fn command_group_without_heading_still_wraps_children_in_group_items() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Command {
                    label: "Palette",
                    CommandList {
                        CommandGroup {
                            CommandItem {
                                value: "calendar",
                                "Calendar"
                            }
                        }
                    }
                }
            }
        });
        let mutations = dom.rebuild_to_vec();
        assert!(
            mutations.edits.iter().any(|m| matches!(
                m,
                dioxus::core::Mutation::SetAttribute { name, .. }
                    if *name == "data-command-group-items"
            )),
            "heading-less CommandGroup must wrap children in monoxus::command::CommandGroupItems"
        );
        assert!(
            mutations.edits.iter().any(|m| matches!(
                m,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if *name == "role" && val == "group"
            )),
            "heading-less CommandGroup must emit role=\"group\" via CommandGroupItems"
        );
    }
}
