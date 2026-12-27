//! A control that shows one value and opens the list of the others.

use std::rc::Rc;

use gpui_kit::base::actions::{SelectDown, SelectUp};
use gpui_kit::base::{Button, Select, TestSupportExt};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Anchor, App, Context, Div, ElementId, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, Point, RenderOnce, ScrollHandle, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Subscription, Window, anchored, deferred, div,
    transparent_black,
};

use crate::design_system::tokens::{radius, size, space};
use crate::design_system::{Icon, theme};

type PickHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// One entry of a picker's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickerOption {
    /// The entry's text.
    pub title: SharedString,
    /// Whether it is the current value.
    pub is_current: bool,
    /// Whether it can be picked.
    pub is_enabled: bool,
}

/// How the closed control looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerLook {
    /// With an edge, in a row of a card.
    Outlined,
    /// Text alone, in the header.
    Quiet,
}

/// A control that shows the current value and opens the list of `options`. It never shows a pick by
/// itself: the caller changes the options when the pick is in force.
#[derive(IntoElement)]
pub struct Picker {
    id: ElementId,
    label: SharedString,
    options: Rc<[PickerOption]>,
    look: PickerLook,
    on_pick: PickHandler,
}

/// What a picker keeps while it is on screen.
struct PickerState {
    is_open: bool,
    highlighted: Option<usize>,
    trigger_focus: FocusHandle,
    list_focus: FocusHandle,
    is_pointer_on_trigger: bool,
    /// Where the pointer was last seen: the system reports a move also when only the content under it
    /// changed, and that must not take the highlight from the keyboard.
    pointer: Point<Pixels>,
    scroll: ScrollHandle,
    _focus_out: Subscription,
}

impl PickerState {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let list_focus = cx.focus_handle();
        // The keyboard went elsewhere, as when the window was left.
        let focus_out = cx.on_focus_out(&list_focus, window, |state, _, _, cx| {
            state.is_open = false;
            cx.notify();
        });

        Self {
            is_open: false,
            highlighted: None,
            trigger_focus: cx.focus_handle(),
            list_focus,
            is_pointer_on_trigger: false,
            pointer: Point::default(),
            scroll: ScrollHandle::new(),
            _focus_out: focus_out,
        }
    }

    fn highlight(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        self.highlighted = index;

        if let Some(index) = index {
            self.scroll.scroll_to_item(index);
        }

        cx.notify();
    }

    /// Highlights the option at `index`, which the pointer is on, if the pointer did move.
    fn pointer_moved(&mut self, position: Point<Pixels>, index: usize, cx: &mut Context<Self>) {
        if self.pointer == position {
            return;
        }

        self.pointer = position;

        if self.highlighted != Some(index) {
            self.highlighted = Some(index);
            cx.notify();
        }
    }
}

impl Picker {
    /// A picker named `label` for assistive technology. `on_pick` gets the index of the option.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        options: Vec<PickerOption>,
        on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            options: options.into(),
            look: PickerLook::Outlined,
            on_pick: Rc::new(on_pick),
        }
    }

    /// Sets how the closed control looks.
    #[must_use]
    pub fn look(mut self, look: PickerLook) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Picker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, PickerState::new);
        let current = self.options.iter().position(|option| option.is_current);
        let title = current.map_or_else(SharedString::default, |index| {
            self.options[index].title.clone()
        });
        let (is_open, trigger_focus) = {
            let state = state.read(cx);

            (state.is_open, state.trigger_focus.clone())
        };

        let set_open = {
            let state = state.clone();

            Rc::new(move |is_open: bool, window: &mut Window, cx: &mut App| {
                set_open(&state, is_open, current, window, cx);
            })
        };
        let toggle = Rc::clone(&set_open);
        let trigger = trigger(
            title.clone(),
            self.look,
            trigger_focus.is_focused(window),
            cx,
        )
        .on_click(move |_, window, cx| toggle(!is_open, window, cx));

        let confirm = {
            let (state, options) = (state.clone(), Rc::clone(&self.options));
            let on_pick = Rc::clone(&self.on_pick);

            move |window: &mut Window, cx: &mut App| {
                if let Some(index) = state.read(cx).highlighted {
                    pick(&state, &options, index, &on_pick, window, cx);
                }
            }
        };

        let hovered = state.clone();
        let select = Select::new(self.id)
            .open(is_open)
            .focus_handle(&trigger_focus)
            .accessibility_label(self.label)
            .accessibility_value(title)
            .on_open_change(move |is_open, window, cx| set_open(is_open, window, cx))
            .on_confirm(confirm)
            .relative()
            .flex_none()
            .child(
                div()
                    .id("trigger-area")
                    .on_hover(move |is_hovered, _, cx| {
                        hovered.update(cx, |state, _| state.is_pointer_on_trigger = *is_hovered);
                    })
                    .child(trigger),
            );

        if !is_open {
            return select;
        }

        select.child(floating_list(&state, &self.options, &self.on_pick, cx))
    }
}

/// The closed control. The surrounding `Select` holds the focus and the name.
fn trigger(title: SharedString, look: PickerLook, is_focused: bool, cx: &App) -> Button {
    let colors = theme::colors(cx);
    let edge = match look {
        _ if is_focused => colors.accent,
        PickerLook::Outlined => colors.line,
        PickerLook::Quiet => transparent_black(),
    };

    Button::new("trigger")
        .focusable(false)
        .h(size::CONTROL)
        .px(space::S)
        .gap(space::S)
        .rounded(radius::ROW)
        .border_1()
        .border_color(edge)
        .text_color(colors.text)
        .whitespace_nowrap()
        .hover(move |style| style.bg(colors.hover))
        .child(title)
        .child(Icon::ChevronDown.draw(size::MENU_CHEVRON, colors.muted))
}

/// The open list, under the right edge of the control.
fn floating_list(
    state: &Entity<PickerState>,
    options: &Rc<[PickerOption]>,
    on_pick: &PickHandler,
    cx: &App,
) -> Div {
    let colors = theme::colors(cx);
    let (highlighted, focus, scroll) = {
        let state = state.read(cx);

        (
            state.highlighted,
            state.list_focus.clone(),
            state.scroll.clone(),
        )
    };

    let rows = options.iter().enumerate().map(|(index, option)| {
        let row = option_row(index, option, highlighted == Some(index), cx);

        if !option.is_enabled {
            return row.test_support().into_any_element();
        }

        let hover_state = state.clone();
        let (state, options) = (state.clone(), Rc::clone(options));
        let on_pick = Rc::clone(on_pick);

        row.on_mouse_move(move |event, _, cx| {
            hover_state.update(cx, |state, cx| {
                state.pointer_moved(event.position, index, cx)
            });
        })
        .on_click(move |_, window, cx| pick(&state, &options, index, &on_pick, window, cx))
        .test_support()
        .into_any_element()
    });

    let step_up = step_action(state, options, -1);
    let step_down = step_action(state, options, 1);
    let dismissed = state.clone();

    let list = div()
        .id("list")
        .track_focus(&focus)
        .occlude()
        .max_h(size::LIST_MAX_HEIGHT)
        .overflow_y_scroll()
        .track_scroll(&scroll)
        .p(space::XXS)
        .rounded(radius::ROW)
        .border_1()
        .border_color(colors.line)
        .bg(colors.card)
        .shadow_md()
        .on_action(move |_: &SelectUp, _, cx| step_up(cx))
        .on_action(move |_: &SelectDown, _, cx| step_down(cx))
        .on_mouse_down_out(move |_, _, cx| {
            dismissed.update(cx, |state, cx| {
                // A press on the control closes the list with the control's own click.
                if !state.is_pointer_on_trigger {
                    state.is_open = false;
                    cx.notify();
                }
            });
        })
        .children(rows);

    div().absolute().top_full().right_0().child(
        deferred(
            anchored()
                .anchor(Anchor::TopRight)
                .snap_to_window_with_margin(space::S)
                .child(div().pt(space::XXS).child(list)),
        )
        .with_priority(1),
    )
}

fn option_row(
    index: usize,
    option: &PickerOption,
    is_highlighted: bool,
    cx: &App,
) -> Stateful<Div> {
    let colors = theme::colors(cx);

    // The dot's column is kept on every row, so the titles line up.
    let dot = div()
        .size(space::XS)
        .flex_none()
        .rounded_full()
        .when(option.is_current, |dot| dot.bg(colors.accent));

    div()
        .id(("option", index))
        .role(gpui_kit::Role::ListBoxOption)
        .aria_label(option.title.clone())
        .aria_selected(option.is_current)
        .h(size::CONTROL)
        .px(space::S)
        .flex()
        .items_center()
        .gap(space::S)
        .rounded(radius::SMALL)
        .whitespace_nowrap()
        .text_color(if option.is_enabled {
            colors.text
        } else {
            colors.muted
        })
        .when(is_highlighted, |row| row.bg(colors.hover))
        .child(dot)
        .child(option.title.clone())
}

fn set_open(
    state: &Entity<PickerState>,
    is_open: bool,
    current: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) {
    let pointer = window.mouse_position();

    let focus = state.update(cx, |state, cx| {
        state.is_open = is_open;
        state.pointer = pointer;
        state.highlight(current, cx);

        if is_open {
            state.list_focus.clone()
        } else {
            state.trigger_focus.clone()
        }
    });

    focus.focus(window, cx);
}

/// Closes the list, then picks the option at `index`, unless it is disabled.
fn pick(
    state: &Entity<PickerState>,
    options: &[PickerOption],
    index: usize,
    on_pick: &PickHandler,
    window: &mut Window,
    cx: &mut App,
) {
    if !options.get(index).is_some_and(|option| option.is_enabled) {
        return;
    }

    set_open(state, false, None, window, cx);
    on_pick(index, window, cx);
}

fn step_action(
    state: &Entity<PickerState>,
    options: &Rc<[PickerOption]>,
    step: isize,
) -> impl Fn(&mut App) + 'static {
    let (state, options) = (state.clone(), Rc::clone(options));

    move |cx| {
        state.update(cx, |state, cx| {
            let next = next_enabled(&options, state.highlighted, step);

            state.highlight(next, cx);
        });
    }
}

/// Returns the enabled option after `current` in the direction of `step`, staying at the first and
/// the last one.
fn next_enabled(options: &[PickerOption], current: Option<usize>, step: isize) -> Option<usize> {
    let mut enabled = (0..options.len()).filter(|&index| options[index].is_enabled);

    match current {
        None if step < 0 => enabled.next_back(),
        None => enabled.next(),
        Some(current) if step < 0 => enabled.rfind(|&index| index < current).or(Some(current)),
        Some(current) => enabled.find(|&index| index > current).or(Some(current)),
    }
}

#[cfg(test)]
mod tests;
