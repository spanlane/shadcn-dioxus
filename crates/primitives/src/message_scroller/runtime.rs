use std::rc::Rc;

use dioxus::prelude::*;

use super::types::{
    AUTOSCROLLING_CLEAR_DELAY_MS, BlockPadding, DEFAULT_SCROLL_EDGE_THRESHOLD,
    DEFAULT_SCROLL_MARGIN, DEFAULT_SCROLL_PREVIOUS_ITEM_PEEK, DefaultScrollPosition, ItemGeometry,
    ItemKey, MessageScrollerCommand, MessageScrollerMode, MessageScrollerScrollable,
    MessageScrollerVisibilityState, ScrollBehavior, ScrollOptions, ViewportMetrics,
};
use super::state::MessageScrollerState;

/// Metadata recorded for each mounted [`super::MessageScrollerItem`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RegisteredMessageItem {
    pub key: ItemKey,
    pub dom_id: String,
    pub message_id: Option<String>,
    pub scroll_anchor: bool,
}

/// Resolved configuration snapshot synced into [`MessageScrollerRuntime`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MessageScrollerConfig {
    pub auto_scroll: bool,
    pub default_scroll_position: Option<DefaultScrollPosition>,
    pub scroll_edge_threshold: f64,
    pub scroll_previous_item_peek: f64,
    pub scroll_margin: f64,
    pub preserve_scroll_on_prepend: bool,
}

impl Default for MessageScrollerConfig {
    fn default() -> Self {
        Self {
            auto_scroll: false,
            default_scroll_position: Some(DefaultScrollPosition::End),
            scroll_edge_threshold: DEFAULT_SCROLL_EDGE_THRESHOLD,
            scroll_previous_item_peek: DEFAULT_SCROLL_PREVIOUS_ITEM_PEEK,
            scroll_margin: DEFAULT_SCROLL_MARGIN,
            preserve_scroll_on_prepend: true,
        }
    }
}

/// Optional configuration supplied on [`super::MessageScrollerProvider`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct MessageScrollerProviderConfig {
    pub auto_scroll: Option<bool>,
    pub default_scroll_position: Option<DefaultScrollPosition>,
    pub scroll_edge_threshold: Option<f64>,
    pub scroll_previous_item_peek: Option<f64>,
    pub scroll_margin: Option<f64>,
}

/// Optional configuration supplied on [`super::MessageScrollerRoot`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MessageScrollerRootConfig {
    pub auto_scroll: Option<bool>,
    pub default_scroll_position: Option<DefaultScrollPosition>,
    pub scroll_edge_threshold: Option<f64>,
    pub scroll_previous_item_peek: Option<f64>,
    pub scroll_margin: Option<f64>,
    pub preserve_scroll_on_prepend: Option<bool>,
}

/// Shared Dioxus runtime backing [`super::MessageScrollerProvider`] and [`super::MessageScrollerRoot`].
#[derive(Clone, Copy, PartialEq)]
pub struct MessageScrollerRuntime {
    pub state: Signal<MessageScrollerState>,
    pub viewport_id: Signal<Option<String>>,
    pub content_id: Signal<Option<String>>,
    pub viewport_mounted: Signal<Option<Rc<MountedData>>>,
    pub viewport_metrics: Signal<ViewportMetrics>,
    pub(crate) items: Signal<Vec<RegisteredMessageItem>>,
    pub(crate) items_rev: Signal<u64>,
    pub(crate) item_geometries: Signal<Vec<ItemGeometry>>,
    pub content_padding: Signal<BlockPadding>,
    configured: CopyValue<bool>,
    next_item_key: CopyValue<u64>,
    autoscroll_timer_gen: CopyValue<u64>,
    content_change_gen: CopyValue<u64>,
    resize_raf_in_flight: CopyValue<bool>,
    provider_config: CopyValue<Option<MessageScrollerProviderConfig>>,
    root_config: CopyValue<Option<MessageScrollerRootConfig>>,
    viewport_preserve_prepend: CopyValue<Option<bool>>,
    provider_on_visibility_change: CopyValue<Option<EventHandler<MessageScrollerVisibilityState>>>,
    root_on_visibility_change: CopyValue<Option<EventHandler<MessageScrollerVisibilityState>>>,
    pub(crate) on_visibility_change: CopyValue<Option<EventHandler<MessageScrollerVisibilityState>>>,
}

impl MessageScrollerRuntime {
    pub fn new() -> Self {
        Self {
            state: Signal::new(MessageScrollerState::new()),
            viewport_id: Signal::new(None),
            content_id: Signal::new(None),
            viewport_mounted: Signal::new(None),
            viewport_metrics: Signal::new(ViewportMetrics::default()),
            items: Signal::new(Vec::new()),
            items_rev: Signal::new(0),
            item_geometries: Signal::new(Vec::new()),
            content_padding: Signal::new(BlockPadding::ZERO),
            configured: CopyValue::new(false),
            next_item_key: CopyValue::new(1),
            autoscroll_timer_gen: CopyValue::new(0),
            content_change_gen: CopyValue::new(0),
            resize_raf_in_flight: CopyValue::new(false),
            provider_config: CopyValue::new(None),
            root_config: CopyValue::new(None),
            viewport_preserve_prepend: CopyValue::new(None),
            provider_on_visibility_change: CopyValue::new(None),
            root_on_visibility_change: CopyValue::new(None),
            on_visibility_change: CopyValue::new(None),
        }
    }

    pub(crate) fn configure_provider(
        &self,
        config: MessageScrollerProviderConfig,
        on_visibility_change: Option<EventHandler<MessageScrollerVisibilityState>>,
    ) {
        let mut p_cfg = self.provider_config;
        p_cfg.set(Some(config));
        let mut p_cb = self.provider_on_visibility_change;
        p_cb.set(on_visibility_change);
        self.apply_resolved_config();
    }

    pub(crate) fn configure_root(
        &self,
        config: MessageScrollerRootConfig,
        on_visibility_change: Option<EventHandler<MessageScrollerVisibilityState>>,
    ) {
        let mut r_cfg = self.root_config;
        r_cfg.set(Some(config));
        let mut r_cb = self.root_on_visibility_change;
        r_cb.set(on_visibility_change);
        self.apply_resolved_config();
    }

    pub(crate) fn set_viewport_preserve_scroll_on_prepend(&self, preserve: Option<bool>) {
        let mut slot = self.viewport_preserve_prepend;
        if slot.try_read().ok().map(|v| *v) != Some(preserve) {
            slot.set(preserve);
            self.apply_resolved_config();
        }
    }

    fn apply_resolved_config(&self) {
        let p_cfg = self.provider_config.try_read().ok().and_then(|g| *g);
        let r_cfg = self.root_config.try_read().ok().and_then(|g| *g);
        let vp_preserve = self
            .viewport_preserve_prepend
            .try_read()
            .ok()
            .and_then(|g| *g);

        let auto_scroll = r_cfg
            .and_then(|r| r.auto_scroll)
            .or_else(|| p_cfg.and_then(|p| p.auto_scroll))
            .unwrap_or(false);

        let default_scroll_position = match (p_cfg, r_cfg) {
            (Some(p), Some(r)) => {
                if p.default_scroll_position.is_some()
                    && r.default_scroll_position == Some(DefaultScrollPosition::End)
                {
                    p.default_scroll_position
                } else {
                    r.default_scroll_position
                }
            }
            (None, Some(r)) => r.default_scroll_position,
            (Some(p), None) => p.default_scroll_position.or(Some(DefaultScrollPosition::End)),
            (None, None) => Some(DefaultScrollPosition::End),
        };

        let scroll_edge_threshold = r_cfg
            .and_then(|r| r.scroll_edge_threshold)
            .or_else(|| p_cfg.and_then(|p| p.scroll_edge_threshold))
            .unwrap_or(DEFAULT_SCROLL_EDGE_THRESHOLD);

        let scroll_previous_item_peek = r_cfg
            .and_then(|r| r.scroll_previous_item_peek)
            .or_else(|| p_cfg.and_then(|p| p.scroll_previous_item_peek))
            .unwrap_or(DEFAULT_SCROLL_PREVIOUS_ITEM_PEEK);

        let scroll_margin = r_cfg
            .and_then(|r| r.scroll_margin)
            .or_else(|| p_cfg.and_then(|p| p.scroll_margin))
            .unwrap_or(DEFAULT_SCROLL_MARGIN);

        let preserve_scroll_on_prepend = vp_preserve
            .or_else(|| r_cfg.and_then(|r| r.preserve_scroll_on_prepend))
            .unwrap_or(true);

        let p_cb = self
            .provider_on_visibility_change
            .try_read()
            .ok()
            .and_then(|g| *g);
        let r_cb = self
            .root_on_visibility_change
            .try_read()
            .ok()
            .and_then(|g| *g);
        let effective_cb = r_cb.or(p_cb);

        self.configure(
            MessageScrollerConfig {
                auto_scroll,
                default_scroll_position,
                scroll_edge_threshold,
                scroll_previous_item_peek,
                scroll_margin,
                preserve_scroll_on_prepend,
            },
            effective_cb,
        );
    }

    pub(crate) fn configure(
        &self,
        config: MessageScrollerConfig,
        on_visibility_change: Option<EventHandler<MessageScrollerVisibilityState>>,
    ) {
        let mut cb_slot = self.on_visibility_change;
        cb_slot.set(on_visibility_change);

        let already_configured = self.configured.try_read().is_ok_and(|g| *g);
        let mut state_sig = self.state;
        if !already_configured {
            let mut configured = self.configured;
            configured.set(true);
            let initial = MessageScrollerState::new()
                .with_auto_scroll(config.auto_scroll)
                .with_default_scroll_position(config.default_scroll_position)
                .with_scroll_edge_threshold(config.scroll_edge_threshold)
                .with_scroll_previous_item_peek(config.scroll_previous_item_peek)
                .with_scroll_margin(config.scroll_margin)
                .with_preserve_scroll_on_prepend(config.preserve_scroll_on_prepend);
            state_sig.set(initial);
            return;
        }

        let needs_update = {
            let s = state_sig.peek();
            s.auto_scroll() != config.auto_scroll
                || s.default_scroll_position() != config.default_scroll_position
                || (s.scroll_edge_threshold() - config.scroll_edge_threshold).abs() > f64::EPSILON
                || (s.scroll_previous_item_peek() - config.scroll_previous_item_peek).abs()
                    > f64::EPSILON
                || (s.scroll_margin() - config.scroll_margin).abs() > f64::EPSILON
                || s.preserve_scroll_on_prepend() != config.preserve_scroll_on_prepend
        };
        if needs_update {
            let mut s = state_sig.write();
            s.set_auto_scroll(config.auto_scroll);
            s.set_default_scroll_position(config.default_scroll_position);
            s.set_scroll_edge_threshold(config.scroll_edge_threshold);
            s.set_scroll_previous_item_peek(config.scroll_previous_item_peek);
            s.set_scroll_margin(config.scroll_margin);
            s.set_preserve_scroll_on_prepend(config.preserve_scroll_on_prepend);
        }
    }

    pub(crate) fn register_viewport(&self, id: String) {
        let mut vid = self.viewport_id;
        if vid.peek().as_deref() != Some(id.as_str()) {
            vid.set(Some(id));
        }
    }

    pub(crate) fn set_viewport_mounted(&self, data: Rc<MountedData>) {
        let mut slot = self.viewport_mounted;
        slot.set(Some(data));
    }

    pub(crate) fn register_content(&self, id: String) {
        let mut cid = self.content_id;
        if cid.peek().as_deref() != Some(id.as_str()) {
            cid.set(Some(id));
        }
    }

    pub(crate) fn items_rev(&self) -> u64 {
        *self.items_rev.read()
    }

    pub(crate) fn register_item(
        &self,
        dom_id: String,
        message_id: Option<String>,
        scroll_anchor: bool,
    ) {
        let mut items_sig = self.items;
        let existing_state = {
            let current = items_sig.peek();
            current.iter().find(|it| it.dom_id == dom_id).map(|it| {
                (
                    it.key,
                    it.message_id == message_id && it.scroll_anchor == scroll_anchor,
                )
            })
        };

        match existing_state {
            Some((_key, true)) => return,
            Some((key, false)) => {
                let mut list = items_sig.write();
                if let Some(existing) = list.iter_mut().find(|it| it.dom_id == dom_id) {
                    existing.key = key;
                    existing.message_id = message_id;
                    existing.scroll_anchor = scroll_anchor;
                }
            }
            None => {
                let mut key_gen = self.next_item_key;
                let next_id = key_gen.try_read().map(|g| *g).unwrap_or(1);
                key_gen.set(next_id.wrapping_add(1));
                let mut list = items_sig.write();
                list.push(RegisteredMessageItem {
                    key: ItemKey(next_id),
                    dom_id,
                    message_id,
                    scroll_anchor,
                });
            }
        }

        let mut rev = self.items_rev;
        let next_rev = rev.peek().wrapping_add(1);
        rev.set(next_rev);
    }

    pub(crate) fn unregister_item(&self, dom_id: &str) {
        let mut items_sig = self.items;
        let removed = if let Ok(mut list) = items_sig.try_write() {
            let before = list.len();
            list.retain(|it| it.dom_id != dom_id);
            list.len() != before
        } else {
            false
        };
        if removed {
            let mut rev = self.items_rev;
            let _ = rev.try_write().map(|mut r| *r = r.wrapping_add(1));
        }
    }

    /// Reads live viewport scroll metrics from the host DOM when available,
    /// falling back to the stored reactive [`ViewportMetrics`] snapshot.
    pub fn measure_viewport(&self) -> ViewportMetrics {
        let vid_opt = self.viewport_id.peek().clone();
        if let Some(vid) = vid_opt.as_deref()
            && let Some(m) = crate::dom::get_element_scroll_metrics(vid)
        {
            let (top, bottom) = crate::dom::get_element_client_rect(vid)
                .map(|r| (r.y, r.y + r.height))
                .unwrap_or((0.0, m.client_height));
            let metrics = ViewportMetrics::new(
                top,
                bottom,
                m.client_height,
                m.scroll_height,
                m.scroll_top,
            );
            let mut sig = self.viewport_metrics;
            if *sig.peek() != metrics {
                let _ = sig.try_write().map(|mut g| *g = metrics);
            }
            return metrics;
        }
        *self.viewport_metrics.peek()
    }

    /// Reads live block padding and flex row-gap from the content container when
    /// mounted in a live DOM, syncing `spacer_gap` onto [`MessageScrollerState`].
    pub fn measure_content_padding(&self) -> BlockPadding {
        let cid_opt = self.content_id.peek().clone();
        if let Some(cid) = cid_opt.as_deref()
            && crate::dom::get_element_client_rect(cid).is_some()
        {
            let (start, end, gap) = crate::dom::measure_content_block_padding_and_gap(cid);
            let padding = BlockPadding::new(start, end);
            let mut pad_sig = self.content_padding;
            if *pad_sig.peek() != padding {
                let _ = pad_sig.try_write().map(|mut p| *p = padding);
            }
            let mut state_sig = self.state;
            if (state_sig.peek().spacer_gap() - gap).abs() > f64::EPSILON {
                let _ = state_sig.try_write().map(|mut s| s.set_spacer_gap(gap));
            }
            return padding;
        }
        *self.content_padding.peek()
    }

    /// Reads live item geometry from the host DOM in true document order via
    /// `query_descendant_order`, falling back to `rect.y` order or explicit
    /// headless `item_geometries` when no live DOM is present.
    pub fn measure_items(&self) -> Vec<ItemGeometry> {
        let registered = self.items.peek().clone();
        if !registered.is_empty() {
            let dom_ids: Vec<&str> = registered.iter().map(|it| it.dom_id.as_str()).collect();
            let ordered_indices = self
                .content_id
                .peek()
                .as_deref()
                .map(|cid| crate::dom::query_descendant_order(cid, &dom_ids))
                .unwrap_or_default();

            let mut measured = Vec::with_capacity(registered.len());
            if !ordered_indices.is_empty() {
                for idx in ordered_indices {
                    let item = &registered[idx];
                    if let Some(rect) = crate::dom::get_element_client_rect(&item.dom_id) {
                        measured.push(ItemGeometry {
                            key: item.key,
                            message_id: item.message_id.clone(),
                            scroll_anchor: item.scroll_anchor,
                            top: rect.y,
                            bottom: rect.y + rect.height,
                            height: rect.height,
                        });
                    }
                }
            } else {
                for item in &registered {
                    if let Some(rect) = crate::dom::get_element_client_rect(&item.dom_id) {
                        measured.push(ItemGeometry {
                            key: item.key,
                            message_id: item.message_id.clone(),
                            scroll_anchor: item.scroll_anchor,
                            top: rect.y,
                            bottom: rect.y + rect.height,
                            height: rect.height,
                        });
                    }
                }
                if measured.len() > 1 {
                    measured.sort_by(|a, b| a.top.total_cmp(&b.top));
                }
            }

            if !measured.is_empty() {
                return measured;
            }
        }

        self.item_geometries.peek().clone()
    }

    /// Feeds synthetic viewport and item metrics into the runtime (useful in
    /// headless VirtualDom environments and unit/integration tests) and
    /// reconciles content and scrollability state.
    pub fn update_metrics(&self, viewport: ViewportMetrics, items: Vec<ItemGeometry>) {
        let mut vp_sig = self.viewport_metrics;
        vp_sig.set(viewport);
        let mut items_sig = self.item_geometries;
        items_sig.set(items.clone());

        let padding = *self.content_padding.peek();
        let mut state_sig = self.state;
        let commands = state_sig
            .write()
            .handle_content_change(&items, &viewport, padding);
        self.execute_commands(commands);
        self.commit_scroll_state_now();
    }

    pub fn scroll_to_start(&self, options: ScrollOptions) {
        let mut state_sig = self.state;
        let commands = state_sig.write().scroll_to_start(options);
        self.execute_commands(commands);
    }

    pub fn scroll_to_end(&self, options: ScrollOptions) {
        let viewport = self.measure_viewport();
        let mut state_sig = self.state;
        let commands = state_sig.write().scroll_to_end(&viewport, options);
        self.execute_commands(commands);
    }

    pub fn scroll_to_message(&self, message_id: &str, options: ScrollOptions) -> bool {
        let viewport = self.measure_viewport();
        let items = self.measure_items();
        let padding = self.measure_content_padding();
        let mut state_sig = self.state;
        let commands = state_sig
            .write()
            .scroll_to_message(message_id, &items, &viewport, padding, options);
        match commands {
            Some(cmds) => {
                self.execute_commands(cmds);
                true
            }
            None => false,
        }
    }

    pub fn handle_user_scroll_intent(&self) {
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.user_scroll_intent();
        }
    }

    pub fn handle_viewport_keydown(&self, key: &str) -> bool {
        let mut state_sig = self.state;
        state_sig
            .try_write()
            .map(|mut s| s.handle_key_down(key))
            .unwrap_or(false)
    }

    pub fn handle_viewport_scroll(&self) {
        let viewport = self.measure_viewport();
        let items = self.measure_items();
        let padding = self.measure_content_padding();
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.commit_scroll_state(&items, &viewport, padding);
            s.capture_prepend_anchor(&items, &viewport);
        }
        self.sync_visibility_now();
    }

    pub(crate) fn schedule_content_change(&self) {
        let mut gen_slot = self.content_change_gen;
        let next_gen = gen_slot
            .try_read()
            .map(|g| g.wrapping_add(1))
            .unwrap_or(1);
        gen_slot.set(next_gen);

        let runtime = *self;
        spawn(async move {
            crate::dom::next_frame().await;
            if gen_slot.try_read().is_ok_and(|g| *g == next_gen) {
                runtime.handle_content_change();
            }
        });
    }

    pub fn handle_content_change(&self) {
        let viewport = self.measure_viewport();
        let items = self.measure_items();
        let padding = self.measure_content_padding();
        let mut state_sig = self.state;
        let commands = match state_sig.try_write() {
            Ok(mut s) => s.handle_content_change(&items, &viewport, padding),
            Err(_) => return,
        };
        self.execute_commands(commands);
    }

    pub(crate) fn schedule_coalesced_resize(&self) {
        let mut in_flight = self.resize_raf_in_flight;
        if in_flight.try_read().is_ok_and(|g| *g) {
            return;
        }
        in_flight.set(true);

        let runtime = *self;
        spawn(async move {
            crate::dom::next_frame().await;
            let mut flag = runtime.resize_raf_in_flight;
            flag.set(false);
            runtime.handle_resize();
        });
    }

    pub fn handle_resize(&self) {
        let viewport = self.measure_viewport();
        let items = self.measure_items();
        let padding = self.measure_content_padding();
        let mut state_sig = self.state;
        let commands = match state_sig.try_write() {
            Ok(mut s) => s.handle_resize(&items, &viewport, padding),
            Err(_) => return,
        };
        self.execute_commands(commands);
    }

    fn commit_scroll_state_now(&self) {
        let viewport = self.measure_viewport();
        let items = self.measure_items();
        let padding = self.measure_content_padding();
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.commit_scroll_state(&items, &viewport, padding);
        }
    }

    fn sync_visibility_now(&self) {
        let viewport = self.measure_viewport();
        let items = self.measure_items();
        let mut state_sig = self.state;
        let changed_snapshot = match state_sig.try_write() {
            Ok(mut s) => {
                // Unified layout-rect visibility across Web and Blitz Native (PRIM-03).
                if s.sync_visibility(&items, &viewport, None) {
                    Some(s.visibility().clone())
                } else {
                    None
                }
            }
            Err(_) => None,
        };
        if let Some(snapshot) = changed_snapshot
            && let Ok(cb_opt) = self.on_visibility_change.try_read()
            && let Some(cb) = *cb_opt
        {
            cb.call(snapshot);
        }
    }

    fn capture_prepend_anchor_now(&self) {
        let post_viewport = self.measure_viewport();
        let post_items = self.measure_items();
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.capture_prepend_anchor(&post_items, &post_viewport);
        }
    }

    fn execute_commands(&self, commands: Vec<MessageScrollerCommand>) {
        for command in commands {
            match command {
                MessageScrollerCommand::ScrollTo {
                    top,
                    behavior,
                    autoscrolling,
                } => {
                    let clamped_top = top.max(0.0);
                    let smooth = matches!(behavior, ScrollBehavior::Smooth);
                    let vid_opt = self.viewport_id.peek().clone();
                    if let Some(vid) = vid_opt.as_deref() {
                        crate::dom::scroll_element_to(vid, clamped_top, smooth);
                    }
                    let mut vp_sig = self.viewport_metrics;
                    if let Ok(mut vp) = vp_sig.try_write() {
                        vp.scroll_top = clamped_top;
                    }
                    if autoscrolling {
                        self.schedule_autoscrolling_clear();
                    }
                }
                MessageScrollerCommand::SetTailSpacerHeight { height: _ } => {
                    // Reflected reactively via `state.read().spacer_attrs()` in `MessageScrollerContent`.
                }
                MessageScrollerCommand::AdjustScrollTop { delta } => {
                    let current = self.measure_viewport().scroll_top;
                    let next = (current + delta).max(0.0);
                    let vid_opt = self.viewport_id.peek().clone();
                    if let Some(vid) = vid_opt.as_deref() {
                        crate::dom::scroll_element_to(vid, next, false);
                    }
                    let mut vp_sig = self.viewport_metrics;
                    if let Ok(mut vp) = vp_sig.try_write() {
                        vp.scroll_top = next;
                    }
                }
                MessageScrollerCommand::CommitState => {
                    self.commit_scroll_state_now();
                }
                MessageScrollerCommand::ScheduleVisibilitySync => {
                    self.sync_visibility_now();
                }
                MessageScrollerCommand::CapturePrependAnchor => {
                    self.capture_prepend_anchor_now();
                }
            }
        }
    }

    fn schedule_autoscrolling_clear(&self) {
        let mut gen_slot = self.autoscroll_timer_gen;
        let next_gen = gen_slot
            .try_read()
            .map(|g| g.wrapping_add(1))
            .unwrap_or(1);
        gen_slot.set(next_gen);

        let state_sig = self.state;
        spawn(async move {
            futures_timer::Delay::new(std::time::Duration::from_millis(
                AUTOSCROLLING_CLEAR_DELAY_MS,
            ))
            .await;
            if gen_slot.try_read().is_ok_and(|g| *g == next_gen) {
                let mut s_sig = state_sig;
                if let Ok(mut s) = s_sig.try_write() {
                    s.set_autoscrolling(false);
                }
            }
        });
    }

    pub fn scrollable(&self) -> MessageScrollerScrollable {
        self.state.read().scrollable()
    }

    pub fn visibility(&self) -> MessageScrollerVisibilityState {
        self.state.read().visibility().clone()
    }

    pub fn handle(&self) -> MessageScrollerHandle {
        MessageScrollerHandle { runtime: *self }
    }
}

impl Default for MessageScrollerRuntime {
    fn default() -> Self {
        Self::new()
    }
}

/// Imperative controller handle returned by [`use_message_scroller`].
#[derive(Clone, Copy, PartialEq)]
pub struct MessageScrollerHandle {
    runtime: MessageScrollerRuntime,
}

impl MessageScrollerHandle {
    pub fn scroll_to_start(&self, options: ScrollOptions) {
        self.runtime.scroll_to_start(options);
    }

    pub fn scroll_to_end(&self, options: ScrollOptions) {
        self.runtime.scroll_to_end(options);
    }

    pub fn scroll_to_message(&self, message_id: &str, options: ScrollOptions) -> bool {
        self.runtime.scroll_to_message(message_id, options)
    }

    pub fn mode(&self) -> MessageScrollerMode {
        self.runtime.state.read().mode()
    }

    pub fn scrollable(&self) -> MessageScrollerScrollable {
        self.runtime.scrollable()
    }

    pub fn visibility(&self) -> MessageScrollerVisibilityState {
        self.runtime.visibility()
    }

    pub fn spacer_height(&self) -> f64 {
        self.runtime.state.read().spacer_height()
    }

    pub fn is_autoscrolling(&self) -> bool {
        self.runtime.state.read().is_autoscrolling()
    }

    pub fn is_pending_default_scroll(&self) -> bool {
        self.runtime.state.read().is_pending_default_scroll()
    }

    pub fn update_metrics(&self, viewport: ViewportMetrics, items: Vec<ItemGeometry>) {
        self.runtime.update_metrics(viewport, items);
    }

    pub fn runtime(&self) -> MessageScrollerRuntime {
        self.runtime
    }
}

/// Context shared across [`super::MessageScrollerProvider`] / [`super::MessageScrollerRoot`]
/// and descendant or sibling controls.
#[derive(Clone, Copy, PartialEq)]
pub struct MessageScrollerContext {
    pub runtime: MessageScrollerRuntime,
}

pub fn use_message_scroller_runtime() -> MessageScrollerRuntime {
    use_hook(MessageScrollerRuntime::new)
}

pub fn use_message_scroller_context() -> MessageScrollerContext {
    use_context::<MessageScrollerContext>()
}

pub fn try_use_message_scroller_context() -> Option<MessageScrollerContext> {
    try_consume_context::<MessageScrollerContext>()
}

/// Returns an imperative [`MessageScrollerHandle`] for the enclosing scroller.
pub fn use_message_scroller() -> MessageScrollerHandle {
    use_message_scroller_context().runtime.handle()
}

/// Subscribes to the enclosing scroller's [`MessageScrollerScrollable`] edge state.
pub fn use_message_scroller_scrollable() -> MessageScrollerScrollable {
    use_message_scroller_context().runtime.scrollable()
}

/// Subscribes to the enclosing scroller's [`MessageScrollerVisibilityState`].
pub fn use_message_scroller_visibility() -> MessageScrollerVisibilityState {
    use_message_scroller_context().runtime.visibility()
}
