#![forbid(unsafe_code)]

pub mod compose;
pub(crate) mod dom;
pub mod message_scroller;
pub mod questionnaire;

pub use self::compose::{
    MergeConfig, MergePropsConfig, collect_user_attrs, is_ime_composing_key, merge_props,
    merge_props_with_config, push_attr_opt, push_event_handler, push_volatile_bool_attr,
    push_volatile_string_attr, use_stable_id,
};
pub use ui_sdk::foundation::shared::{Direction, ScopeHandle, data_presence_attr};
