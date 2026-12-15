//! Resizable panel group, panel, and splitter handle components composed atop
//! `monoxus::resizable`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

pub use monoxus::resizable::{
    OptionalResizableSize, PanelConstraints, ResizableDirection, ResizableOrientation,
    ResizableSize, ResizableStorageHandle,
};

const RESIZABLE_PANEL_GROUP_CLASS: &str =
    "cn-resizable-panel-group flex h-full w-full aria-[orientation=vertical]:flex-col";
const RESIZABLE_HANDLE_CLASS: &str = "cn-resizable-handle relative flex w-px items-center justify-center bg-border ring-offset-background after:absolute after:inset-y-0 after:left-1/2 after:w-1 after:-translate-x-1/2 focus-visible:ring-1 focus-visible:ring-ring focus-visible:outline-hidden aria-[orientation=horizontal]:h-px aria-[orientation=horizontal]:w-full aria-[orientation=horizontal]:after:inset-y-auto aria-[orientation=horizontal]:after:left-0 aria-[orientation=horizontal]:after:h-1 aria-[orientation=horizontal]:after:w-full aria-[orientation=horizontal]:after:translate-x-0 aria-[orientation=horizontal]:after:-translate-y-1/2 [&[aria-orientation=horizontal]>div]:rotate-90";
const RESIZABLE_HANDLE_ICON_CLASS: &str = "cn-resizable-handle-icon z-10 flex shrink-0";

fn resizable_panel_group_class(orientation: ResizableOrientation, class: Option<&str>) -> String {
    let blitz_dir = match orientation {
        ResizableOrientation::Vertical => "flex-col",
        ResizableOrientation::Horizontal => "",
    };
    crate::utils::cn([
        RESIZABLE_PANEL_GROUP_CLASS,
        blitz_dir,
        class.unwrap_or_default(),
    ])
}

fn resizable_handle_class(orientation: ResizableOrientation, class: Option<&str>) -> String {
    let blitz_axis = match orientation {
        ResizableOrientation::Vertical => "h-px w-full cursor-row-resize",
        ResizableOrientation::Horizontal => "w-px cursor-col-resize",
    };
    crate::utils::cn([
        RESIZABLE_HANDLE_CLASS,
        blitz_axis,
        class.unwrap_or_default(),
    ])
}

fn resizable_handle_icon_class(orientation: ResizableOrientation) -> String {
    let blitz_rot = match orientation {
        ResizableOrientation::Vertical => "rotate-90",
        ResizableOrientation::Horizontal => "",
    };
    crate::utils::cn([RESIZABLE_HANDLE_ICON_CLASS, blitz_rot])
}

/// Properties for [`ResizablePanelGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct ResizablePanelGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub orientation: ResizableOrientation,
    #[props(default, into)]
    pub direction: Option<ResizableDirection>,
    #[props(default)]
    pub layout: Option<Vec<f64>>,
    #[props(default)]
    pub default_layout: Option<Vec<f64>>,
    #[props(default, into)]
    pub auto_save_id: Option<String>,
    #[props(default)]
    pub storage: Option<ResizableStorageHandle>,
    #[props(default)]
    pub on_layout_change: Option<EventHandler<Vec<f64>>>,
    #[props(default)]
    pub on_layout_commit: Option<EventHandler<Vec<f64>>>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = 1.0)]
    pub step: f64,
    #[props(default = 10.0)]
    pub large_step: f64,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Flex container coordinating resizable panels and splitter handles.
#[component]
pub fn ResizablePanelGroup(props: ResizablePanelGroupProps) -> Element {
    let merged_class = resizable_panel_group_class(props.orientation, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "resizable-panel-group",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::resizable::ResizablePanelGroup {
            id: props.id,
            orientation: props.orientation,
            direction: props.direction,
            layout: props.layout,
            default_layout: props.default_layout,
            auto_save_id: props.auto_save_id,
            storage: props.storage,
            on_layout_change: props.on_layout_change,
            on_layout_commit: props.on_layout_commit,
            disabled: props.disabled,
            step: props.step,
            large_step: props.large_step,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`ResizablePanel`].
#[derive(Clone, PartialEq, Props)]
pub struct ResizablePanelProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub order: Option<usize>,
    #[props(default, into)]
    pub default_size: OptionalResizableSize,
    #[props(default = ResizableSize::Percent(0.0), into)]
    pub min_size: ResizableSize,
    #[props(default = ResizableSize::Percent(100.0), into)]
    pub max_size: ResizableSize,
    #[props(default = false)]
    pub collapsible: bool,
    #[props(default = ResizableSize::Percent(0.0), into)]
    pub collapsed_size: ResizableSize,
    #[props(default)]
    pub on_collapse: Option<EventHandler<()>>,
    #[props(default)]
    pub on_expand: Option<EventHandler<()>>,
    #[props(default)]
    pub on_resize: Option<EventHandler<f64>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Individual panel inside a [`ResizablePanelGroup`].
#[component]
pub fn ResizablePanel(props: ResizablePanelProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "resizable-panel", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::resizable::ResizablePanel {
            id: props.id,
            order: props.order,
            default_size: props.default_size,
            min_size: props.min_size,
            max_size: props.max_size,
            collapsible: props.collapsible,
            collapsed_size: props.collapsed_size,
            on_collapse: props.on_collapse,
            on_expand: props.on_expand,
            on_resize: props.on_resize,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`ResizableHandle`].
#[derive(Clone, PartialEq, Props)]
pub struct ResizableHandleProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub order: Option<usize>,
    #[props(default = false)]
    pub with_handle: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_dragging: Option<EventHandler<bool>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Draggable and keyboard-accessible splitter handle between two [`ResizablePanel`]s.
#[component]
pub fn ResizableHandle(props: ResizableHandleProps) -> Element {
    let orientation = monoxus::resizable::use_resizable_group_context().orientation();
    let merged_class = resizable_handle_class(orientation, props.class.as_deref());
    let icon_class = resizable_handle_icon_class(orientation);
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "resizable-handle", None, false)],
        props.attributes,
    );

    let handle_children = if props.with_handle || props.children.is_some() {
        Some(rsx! {
            if props.with_handle {
                div { class: "{icon_class}" }
            }
            {props.children}
        })
    } else {
        None
    };

    rsx! {
        monoxus::resizable::ResizableHandle {
            id: props.id,
            order: props.order,
            disabled: props.disabled,
            on_dragging: props.on_dragging,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            children: handle_children,
        }
    }
}

pub use self::{
    ResizablePanelGroup as PanelGroup,
    ResizablePanelGroupProps as PanelGroupProps,
    ResizablePanel as Panel,
    ResizablePanelProps as PanelProps,
    ResizableHandle as Handle,
    ResizableHandleProps as HandleProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resizable_class_helpers_apply_blitz_orientation_tokens() {
        let h_group =
            resizable_panel_group_class(ResizableOrientation::Horizontal, Some("tracking-wide"));
        let h_group_tokens: Vec<&str> = h_group.split_whitespace().collect();
        assert!(h_group_tokens.contains(&"flex"));
        assert!(h_group_tokens.contains(&"tracking-wide"));
        assert!(!h_group_tokens.contains(&"flex-col"));

        let v_group = resizable_panel_group_class(ResizableOrientation::Vertical, None);
        let v_group_tokens: Vec<&str> = v_group.split_whitespace().collect();
        assert!(v_group_tokens.contains(&"flex-col"));

        let h_handle = resizable_handle_class(ResizableOrientation::Horizontal, None);
        let h_handle_tokens: Vec<&str> = h_handle.split_whitespace().collect();
        assert!(h_handle_tokens.contains(&"relative"));
        assert!(h_handle_tokens.contains(&"w-px"));
        assert!(h_handle_tokens.contains(&"cursor-col-resize"));
        assert!(!h_handle_tokens.contains(&"h-full"));

        let v_handle =
            resizable_handle_class(ResizableOrientation::Vertical, Some("tracking-wide"));
        let v_handle_tokens: Vec<&str> = v_handle.split_whitespace().collect();
        assert!(v_handle_tokens.contains(&"h-px"));
        assert!(v_handle_tokens.contains(&"w-full"));
        assert!(v_handle_tokens.contains(&"aria-[orientation=horizontal]:after:inset-y-auto"));
        assert!(v_handle_tokens.contains(&"tracking-wide"));

        let v_icon = resizable_handle_icon_class(ResizableOrientation::Vertical);
        let v_icon_tokens: Vec<&str> = v_icon.split_whitespace().collect();
        assert!(v_icon_tokens.contains(&"z-10"));
        assert!(v_icon_tokens.contains(&"rotate-90"));

        let h_icon = resizable_handle_icon_class(ResizableOrientation::Horizontal);
        let h_icon_tokens: Vec<&str> = h_icon.split_whitespace().collect();
        assert!(h_icon_tokens.contains(&"z-10"));
        assert!(!h_icon_tokens.contains(&"rotate-90"));
    }

    #[test]
    fn resizable_mounts_horizontal_and_vertical_groups_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                ResizablePanelGroup {
                    orientation: ResizableOrientation::Horizontal,
                    ResizablePanel { default_size: Some(50.0), "Left" }
                    ResizableHandle { with_handle: true }
                    ResizablePanel {
                        default_size: Some(50.0),
                        ResizablePanelGroup {
                            orientation: ResizableOrientation::Vertical,
                            ResizablePanel { default_size: Some(50.0), "Top" }
                            ResizableHandle { with_handle: true }
                            ResizablePanel { default_size: Some(50.0), "Bottom" }
                        }
                    }
                }
            }
        });
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);

        let style_vals: Vec<String> = mutations
            .edits
            .iter()
            .filter_map(|edit| match edit {
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "style" => Some(val.clone()),
                _ => None,
            })
            .collect();
        for style in &style_vals {
            assert!(
                !style.contains("min-width: 4px") && !style.contains("min-height: 4px"),
                "ResizableHandle must not inject inline 4px min-size: {style}"
            );
            assert!(
                !style.contains("width: 100%") && !style.contains("height: 100%"),
                "ResizablePanelGroup must not inject inline 100% sizing: {style}"
            );
        }
    }
}
