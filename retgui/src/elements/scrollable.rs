use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;

use issho::{AccessEvent, ScrollAmount, ScrollEvent};

use retgui_primitives::NonNegativeF32;
use retgui_primitives::geometry::borders::CssRoundedRect;
use retgui_primitives::geometry::{Point, Vec2};
use retgui_primitives::geometry::{Rectangle, Size};

use retgui_renderer::RenderList;

use winit::event::{ElementState, TabletToolKind};
use winit::keyboard::KeyCode;

use crate::app::queue_event;
use crate::elements::element_data::ElementData;
use crate::elements::{DynElement, ElementInternals};
use crate::events::{Event, EventKind, PointerButton, PointerKind, ScrollDelta, ScrollEvent as RetGuiScrollEvent};
use crate::layout::layout::{CssComputedBorder, Layout, draw_borders_generic};
use crate::style::{
    Animation, DEFAULT_FONT_SIZE, DEFAULT_LINE_HEIGHT, Overflow, Repeat, Style, TextStyle, TimingFunction,
};

use self::physics::ScrollPhysics;

mod physics;

/**

A scrollable gives an element the ability to scroll(transform) through overflowed children.
Internally when an element is created, it specifies if it is a scrollable. When an element specifics
that it is a scrollable, the element should call `on_scroll_events` in `on_events` and
`apply_scroll_layout` in apply_layout, so that scroll specific data is updated.

The element trait contains trait methods for user-level scroll methods,
but the internals of those APIs are defined in this file.
User API methods include:
    - scroll_to
    - scroll_by
    - scroll_to_child_by_id_with_options
    - scroll_to_top
    - scroll_to_bottom
**/

#[derive(Default, Clone, Copy)]
pub enum ScrollToBox {
    MarginBox,
    #[default]
    BorderBox,
    PaddingBox,
    ContentBox,
}

#[derive(Default, Clone, Copy)]
pub struct ScrollOptions {
    /// Which box the top of the scroll thumb will start at.
    pub to: ScrollToBox,
    pub offset: Option<Point>,
    // todo: Add an option to align the element itself in the scroll container.
}

impl ScrollOptions {
    pub fn new(to: ScrollToBox, offset: Point) -> Self {
        ScrollOptions {
            to,
            offset: Some(offset),
        }
    }
}

/// Stores state for elements with a scrollbar.
#[derive(Debug, Clone, Copy)]
pub struct ScrollState {
    /// The total amount of vertical scroll.
    scroll_y: f32,
    // Non-text scrollables use these metrics for a one-line scroll.
    scroll_font_size: f32,
    scroll_line_height: f32,

    physics: ScrollPhysics,

    // True if the scroll changes are new.
    is_new: bool,
}

impl Default for ScrollState {
    fn default() -> Self {
        Self {
            scroll_y: 0.0,
            scroll_font_size: DEFAULT_FONT_SIZE,
            scroll_line_height: DEFAULT_LINE_HEIGHT,
            physics: ScrollPhysics::Idle,
            is_new: false,
        }
    }
}

impl ScrollState {
    pub(crate) fn set_scroll_font_size(&mut self, size: f32) {
        self.scroll_font_size = size;
    }

    pub(crate) fn set_scroll_line_height(&mut self, height: f32) {
        self.scroll_line_height = height;
    }

    pub(crate) fn line_step(&self, text_style: Option<&TextStyle>) -> f32 {
        let (size, height) = match text_style {
            Some(text) => (text.font_size, text.line_height),
            None => (self.scroll_font_size, self.scroll_line_height),
        };
        size.max(12.0) * height
    }

    /// Returns the total amount of vertical scroll.
    pub fn scroll_y(&self) -> f32 {
        self.scroll_y
    }

    pub fn mark_old(&mut self) {
        self.is_new = false;
    }

    pub fn is_new(&self) -> bool {
        self.is_new
    }

    /// Sets the total amount of vertical scroll.
    ///
    /// # Panics
    ///
    /// This function will panic if `scroll_y` is less than zero.
    pub fn set_scroll_y(&mut self, scroll_y: f32) {
        if scroll_y < 0.0 {
            panic!("Scroll cannot be negative.");
        }
        self.stop_motion();
        self.is_new = true;
        self.scroll_y = scroll_y;
    }

    pub(super) fn stop_motion(&mut self) {
        if self.physics.is_moving() {
            self.physics = ScrollPhysics::Idle;
        }
    }

    pub(super) fn cancel_scroll(&mut self) {
        self.physics = ScrollPhysics::Idle;
    }

    pub(super) fn is_dragging(&self) -> bool {
        self.physics.is_dragging()
    }

    pub(super) fn is_moving(&self) -> bool {
        self.physics.is_moving()
    }
}

pub(crate) fn scroll_to_bottom(data: &mut ElementData) -> bool {
    let bottom_y = data.layout.max_scroll_y;
    scroll_to(data, bottom_y)
}

pub(crate) fn scroll_to_top(data: &mut ElementData) -> bool {
    scroll_to(data, 0.0)
}

/// Scroll to y. A valid y is in the interval [0, max_scroll_y].
pub(crate) fn scroll_to(data: &mut ElementData, y: f32) -> bool {
    if !data.is_scrollable() {
        return false;
    }

    if !set_scroll_y(&mut data.layout, y) {
        return false;
    }
    notify_scroll(data);
    true
}

fn notify_scroll(data: &mut ElementData) {
    data.apply_accessibility_scroll_data();

    let target = DynElement::new(data.me.upgrade().unwrap());
    queue_event(EventKind::Scroll(RetGuiScrollEvent::new(target)));
}

/// Scroll an amount y from the current scroll position.
pub(crate) fn scroll_by(data: &mut ElementData, y: f32) -> bool {
    scroll_to(data, data.scroll().scroll_y() + y)
}

/// Scrolls to a child with the `id` and uses level-order traversal.
pub(crate) fn scroll_to_child_by_id_with_options(data: &mut ElementData, id: &str, options: ScrollOptions) -> bool {
    let mut child_y: Option<f32> = None;
    if !data.is_scrollable() {
        return false;
    }

    let mut queue: VecDeque<(Rc<RefCell<dyn ElementInternals>>, Point)> = VecDeque::new();
    for child in data.children.as_slice() {
        let position = child.borrow().element_data().layout.local_box_in_parent().position;
        queue.push_back((child.clone().inner, position));
    }

    let top_py = data.layout.local_box().padding_rectangle_position().y as f32;

    while let Some((child, offset)) = queue.pop_front() {
        let child = child.borrow();
        let element_data = child.element_data();
        if let Some(child_id) = element_data.id.as_ref()
            && child_id.as_str() == id
        {
            let local_box = element_data.layout.local_box();
            let position = match options.to {
                ScrollToBox::BorderBox => local_box.border_rectangle_position(),
                ScrollToBox::MarginBox => local_box.margin_rectangle_position(),
                ScrollToBox::PaddingBox => local_box.padding_rectangle_position(),
                ScrollToBox::ContentBox => local_box.content_rectangle_position(),
            };
            let distance_from_parent = offset.y as f32 + position.y as f32 - top_py;
            child_y = Some(distance_from_parent);
            break;
        }

        for descendant in &child.element_data().children {
            let local_position = descendant.borrow().element_data().layout.local_box_in_parent().position;
            queue.push_back((
                descendant.clone().inner,
                Point::new(offset.x + local_position.x, offset.y + local_position.y),
            ));
        }
    }

    if let Some(child_y) = child_y {
        let offset = options.offset.unwrap_or(Point::new(0.0, 0.0));
        scroll_to(data, child_y + offset.y as f32)
    } else {
        false
    }
}

/// Computes the scrollbar's tack and thumb layout.
pub(crate) fn apply_scroll_layout(style: &Style, layout: &mut Layout, gummy_layout: &gummy::Layout) {
    layout.scrollbar_thumb_margin = style.get_scrollbar_thumb_margin();
    layout.scrollbar_thumb_radius = style.get_scrollbar_thumb_radius();

    layout.scrollbar_size = Size::new(gummy_layout.scrollbar_size.width, gummy_layout.scrollbar_size.height);
    layout.computed_scrollbar_size = Size::new(gummy_layout.scroll_width(), gummy_layout.scroll_height());
    let state = &mut layout.scroll_state;

    if style.get_overflow()[1] != Overflow::Scroll {
        state.cancel_scroll();
        return;
    }

    let local_box = layout.computed_box;

    // Client Height = padding box height.
    let padding = local_box.padding_rectangle();
    let client_height = padding.height();

    let mut content_height = layout.content_size.height;
    // Gummy is adding the top border and padding height to the content size.
    content_height -= local_box.border.top;
    content_height -= local_box.padding.top;

    // Content Size = overflowed content size + padding
    // Scroll Height = Content Size
    let scroll_height = (content_height + local_box.padding.bottom + local_box.padding.top).max(1.0);
    let scroll_track_width = layout.scrollbar_size.width;

    let max_scroll_y = (scroll_height - client_height).max(0.0);
    layout.max_scroll_y = max_scroll_y;
    // The scroll amount can be updated by the user, but it should be clamped here when
    // the computed max scroll height is calculated.
    if state.scroll_y > max_scroll_y || max_scroll_y == 0.0 {
        state.stop_motion();
    }
    state.scroll_y = state.scroll_y.min(max_scroll_y);

    let mut track = padding;
    track.set_x(padding.right() - scroll_track_width);
    track.set_width(NonNegativeF32::new(scroll_track_width).expect("scrollbar width must be non-negative"));
    layout.computed_scroll_track = track;

    let visible_y = (client_height / scroll_height).clamp(0.0, 1.0);
    let scroll_thumb_height = client_height * visible_y;
    let scroll_thumb_height = scroll_thumb_height.max(15.0);
    let thumb_margin = layout.scrollbar_thumb_margin;
    let scroll_thumb_width = (scroll_track_width - (thumb_margin.left + thumb_margin.right)).max(0.0);
    let scroll_thumb_height = (scroll_thumb_height - (thumb_margin.top + thumb_margin.bottom)).max(0.0);

    layout.computed_scroll_thumb = Rectangle::new(
        layout.computed_scroll_track.x() + thumb_margin.left,
        layout.computed_scroll_track.y() + thumb_margin.top,
        NonNegativeF32::new(scroll_thumb_width).unwrap(),
        NonNegativeF32::new(scroll_thumb_height).unwrap(),
    );
    update_scroll_thumb_position(layout);
    layout.scroll_state.mark_old();
}

/// Updates a scroll offset and its thumb geometry without invalidating layout.
/// Child movement is applied later by the draw traversal's local transform.
pub(crate) fn set_scroll_y(layout: &mut Layout, y: f32) -> bool {
    layout.scroll_state.stop_motion();
    let y = y.max(0.0);
    let y = if layout.computed_scroll_track.height() > 0.0 {
        y.min(layout.max_scroll_y)
    } else {
        y
    };

    update_scroll_y(layout, y)
}

fn update_scroll_y(layout: &mut Layout, y: f32) -> bool {
    if layout.scroll_state.scroll_y == y {
        return false;
    }
    layout.scroll_state.scroll_y = y;
    layout.scroll_state.is_new = layout.computed_scroll_track.height() <= 0.0;
    update_scroll_thumb_position(layout);
    true
}

fn scroll_thumb_travel(layout: &Layout) -> f32 {
    let margin = layout.scrollbar_thumb_margin;
    (layout.computed_scroll_track.height() - layout.computed_scroll_thumb.height() - margin.top - margin.bottom)
        .max(0.0)
}

fn update_scroll_thumb_position(layout: &mut Layout) {
    let travel = scroll_thumb_travel(layout);
    let margin = layout.scrollbar_thumb_margin;
    let track = layout.computed_scroll_track;
    let thumb = &mut layout.computed_scroll_thumb;
    let offset = if layout.max_scroll_y > 0.0 {
        layout.scroll_state.scroll_y() / layout.max_scroll_y * travel
    } else {
        0.0
    };
    thumb.set_y(track.y() + margin.top + offset);
}

fn start_scroll(element: &mut dyn ElementInternals) {
    element.request_window_redraw();
    let data = element.element_data_mut();
    // A text editor may already be receiving ticks for cursor blink.
    if data.animations.iter().any(|animation| animation.key_frames.is_empty()) {
        return;
    }

    let should_schedule = data.animations.is_empty();
    data.animations.push(Animation::new(
        Duration::from_secs(1),
        Repeat::Forever,
        TimingFunction::Linear,
    ));
    if should_schedule {
        element.schedule_element_animations();
    }
}

pub(super) fn update_scroll(element: &mut (impl ElementInternals + ?Sized), cursor_blink: bool) {
    let Some(timer) = element
        .element_data()
        .animations
        .iter()
        .position(|animation| animation.key_frames.is_empty())
    else {
        return;
    };
    if let Some(layout) = element.scroll_layout_mut()
        && let Some(y) = layout.scroll_state.physics.advance_frame(layout.max_scroll_y)
    {
        let moving = layout.scroll_state.is_moving();
        if update_scroll_y(layout, y) {
            notify_scroll(element.element_data_mut());
        }
        if moving {
            element.element_data_mut().animations[timer].refresh_interval = Some(Duration::ZERO);
            return;
        }
    }

    if !cursor_blink {
        let data = element.element_data_mut();
        data.animations.remove(timer);
        if data.animations.is_empty() {
            element.cancel_element_animations();
        }
    }
}

pub(crate) fn handle_scroll_logic(element: &mut dyn ElementInternals, event: &mut EventKind) {
    handle_scroll_logic_internal(element, event, true);
}

pub(super) fn handle_scroll_logic_internal(
    element: &mut dyn ElementInternals,
    event: &mut EventKind,
    focus_on_pointer_down: bool,
) {
    let line_step = match event {
        EventKind::PointerScroll(_) | EventKind::KeyDown(_) => {
            element.get_scroll_state().line_step(element.text_style())
        }
        _ => 0.0,
    };
    let Some(layout) = element.scroll_layout_mut() else {
        return;
    };
    let max = layout.max_scroll_y;
    let current = layout.scroll_state.scroll_y();
    let drag_pointer = layout.scroll_state.physics.drag_pointer();
    let mut changed = false;
    match event {
        EventKind::PointerScroll(wheel) => {
            wheel.stop_propagation();
            wheel.prevent_default();
            let delta = -scroll_delta_y_in_logical_pixels(
                wheel.delta,
                wheel.state.scale_factor,
                line_step,
                layout.computed_scroll_track.height(),
            );
            if !delta.is_finite() || delta == 0.0 || drag_pointer.is_some() {
                return;
            }
            if matches!(wheel.delta, ScrollDelta::LineDelta(..)) {
                layout.scroll_state.physics.wheel(current, delta, max);
                if layout.scroll_state.is_moving() {
                    start_scroll(element);
                }
            } else {
                // High-resolution devices can already supply momentum in pixel deltas.
                changed = set_scroll_y(layout, (current + delta).clamp(0.0, max));
            }
        }
        EventKind::PointerDown(button) if button.button == Some(PointerButton::Left) => {
            if drag_pointer.is_some() {
                return;
            }
            layout.scroll_state.stop_motion();
            let point = button.state.logical_point();
            let thumb = layout.world_scroll_thumb().contains(&point);
            let track = layout.world_scroll_track();
            let touch = matches!(
                button.pointer_id.pointer_kind,
                PointerKind::Touch(_) | PointerKind::TabletTool(TabletToolKind::Finger)
            );
            let content_drag = touch
                && max > 0.0
                && layout.world_box().padding_rectangle().contains(&point)
                && !track.contains(&point);
            if thumb || content_drag {
                layout
                    .scroll_state
                    .physics
                    .begin_drag(button.pointer_id, point.y, content_drag);
                element.set_pointer_capture(button.pointer_id);
                button.stop_propagation();
                button.prevent_default();
            } else if track.contains(&point) && track.height() > 0.0 {
                let percent = (point.y as f32 - track.y()) / track.height();
                changed = set_scroll_y(layout, percent * max);
                button.stop_propagation();
                button.prevent_default();
            }
            if focus_on_pointer_down && button.target() == button.current_target() {
                element.focus();
                button.stop_propagation();
            }
        }
        EventKind::PointerUp(button)
            if button.button == Some(PointerButton::Left) && drag_pointer == Some(button.pointer_id) =>
        {
            layout.scroll_state.physics.release(current, max);
            if layout.scroll_state.is_moving() {
                start_scroll(element);
            }
            element.release_pointer_capture(button.pointer_id);
            button.stop_propagation();
            button.prevent_default();
        }
        EventKind::LostPointerCapture(event) if drag_pointer == Some(event.pointer_id) => {
            layout.scroll_state.cancel_scroll();
        }
        EventKind::PointerMoved(moved) if drag_pointer == Some(moved.pointer_id) => {
            let travel = scroll_thumb_travel(layout);
            let thumb_scale = if travel > 0.0 { max / travel } else { 0.0 };
            let delta = layout
                .scroll_state
                .physics
                .drag_to(moved.current.logical_point().y, thumb_scale);
            changed = update_scroll_y(layout, (current + delta).clamp(0.0, max));
            moved.stop_propagation();
            moved.prevent_default();
        }
        EventKind::KeyDown(key)
            if key.state == ElementState::Pressed
                && !key.modifiers.control_key()
                && !key.modifiers.alt_key()
                && !key.modifiers.meta_key()
                && max > 0.0 =>
        {
            let page_height = layout.local_box().padding_rectangle().height();
            let target = match key.code {
                KeyCode::ArrowUp => current - line_step,
                KeyCode::ArrowDown => current + line_step,
                KeyCode::PageUp => current - page_height,
                KeyCode::PageDown => current + page_height,
                KeyCode::Home => 0.0,
                KeyCode::End => max,
                _ => return,
            };
            changed = set_scroll_y(layout, target.clamp(0.0, max));
            key.stop_propagation();
            key.prevent_default();
        }
        _ => {}
    }

    if changed {
        notify_scroll(element.element_data_mut());
        element.request_window_redraw();
    }
}

pub(crate) fn handle_accessibility_scroll_event(element: &mut dyn ElementInternals, event: &AccessEvent) {
    match event {
        AccessEvent::Scroll(scroll_event) => {
            if scroll_from_accessibility(element, *scroll_event) {
                element.request_window_redraw();
            }
        }
        AccessEvent::ScrollIntoView => {
            scroll_into_view(element);
        }
        _ => {}
    }
}

fn scroll_from_accessibility(element: &mut dyn ElementInternals, event: ScrollEvent) -> bool {
    let data = element.element_data();
    if !data.is_scrollable() {
        return false;
    }

    let current = data.layout.scroll_state.scroll_y();
    let viewport_height = data.layout.local_box().padding_rectangle().height();
    let line_height = data.layout.scroll_state.line_step(element.text_style());
    let target = match event.vertical {
        ScrollAmount::SmallIncrement => current + line_height,
        ScrollAmount::LargeIncrement => current + viewport_height,
        ScrollAmount::SmallDecrement => current - line_height,
        ScrollAmount::LargeDecrement => current - viewport_height,
        ScrollAmount::NoChange => return false,
        ScrollAmount::GoToPercentage(percentage) => {
            // UIA uses -1 (ScrollPatternNoScroll) when an axis should not change.
            if !percentage.is_finite() || percentage < 0.0 {
                return false;
            }
            data.layout.max_scroll_y * (percentage.clamp(0.0, 100.0) as f32 / 100.0)
        }
    };

    scroll_to(element.element_data_mut(), target)
}

fn scroll_into_view(element: &mut dyn ElementInternals) -> bool {
    let target = element.element_data().layout.world_box().border_rectangle();
    let mut ancestor = element.element_data().parent.clone();

    while let Some(ancestor_weak) = ancestor {
        let Some(ancestor_rc) = ancestor_weak.upgrade() else {
            return false;
        };

        let (next_ancestor, target_scroll) = {
            let ancestor = ancestor_rc.borrow();
            let data = ancestor.element_data();
            let next_ancestor = data.parent.clone();

            if !data.is_scrollable() {
                (next_ancestor, None)
            } else {
                let viewport = data.layout.world_box().padding_rectangle();
                let current = data.layout.scroll_state.scroll_y();
                let delta = if target.top() < viewport.top() {
                    target.top() - viewport.top()
                } else if target.bottom() > viewport.bottom() {
                    target.bottom() - viewport.bottom()
                } else {
                    0.0
                };
                (next_ancestor, Some(current + delta))
            }
        };

        if let Some(target_scroll) = target_scroll {
            let changed = scroll_to(ancestor_rc.borrow_mut().element_data_mut(), target_scroll);
            if changed {
                ancestor_rc.borrow().request_window_redraw();
            }
            return changed;
        }

        ancestor = next_ancestor;
    }

    false
}

fn scroll_delta_y_in_logical_pixels(delta: ScrollDelta, scale_factor: f64, line_height: f32, page_height: f32) -> f32 {
    match delta {
        ScrollDelta::LineDelta(_, y) => y * crate::platform::wheel_line_height(line_height, page_height),
        ScrollDelta::PixelDelta(physical) => (physical.y / scale_factor) as f32,
        _ => 0.0,
    }
}

pub fn draw_scrollbar(style: &Style, layout: &Layout, render_list: &mut RenderList, scale_factor: f64) {
    if !(layout.is_scrollable_layout() && style.get_overflow()[1] == Overflow::Scroll) {
        return;
    }

    let border_color = style.get_border_color();
    let scrollbar_brush = style.get_scrollbar_brush();
    let scrollbar_thumb_radius = style
        .get_scrollbar_thumb_radius()
        .map(|radii| Vec2::new(radii.0 as f64 * scale_factor, radii.1 as f64 * scale_factor));
    // let scrollbar_thumb_radius = self.element_data().current_style().
    let track_rect = layout.computed_scroll_track.scale(scale_factor);
    let thumb_rect = layout.computed_scroll_thumb.scale(scale_factor);

    let border_spec = CssRoundedRect::new(thumb_rect.to_kurbo(), [0.0, 0.0, 0.0, 0.0], scrollbar_thumb_radius);
    let computed_border_spec = CssComputedBorder::new(border_spec);

    render_list.draw_rect(track_rect, scrollbar_brush.track_color);
    draw_borders_generic(
        render_list,
        &computed_border_spec,
        border_color.to_array(),
        scrollbar_brush.thumb_color,
    );
}
