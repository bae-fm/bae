use std::rc::Rc;

use gpui::prelude::*;
use gpui::{actions, App, Div, FocusHandle, Hsla, KeyBinding, Role, Stateful, Toggled, Window};

actions!(bae, [PreviousRadioOption, NextRadioOption]);

const RADIO_GROUP: &str = "BaeRadioGroup";

pub(super) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("left", PreviousRadioOption, Some(RADIO_GROUP)),
        KeyBinding::new("up", PreviousRadioOption, Some(RADIO_GROUP)),
        KeyBinding::new("right", NextRadioOption, Some(RADIO_GROUP)),
        KeyBinding::new("down", NextRadioOption, Some(RADIO_GROUP)),
    ]);
}

/// A radio option and the state supplied by the control that renders it.
pub struct RadioOption {
    pub element: Stateful<Div>,
    /// Use `None` when the option can't be selected.
    pub focus: Option<FocusHandle>,
    pub checked: bool,
}

/// Expose one tab stop. The arrow keys and the option's click action both
/// select through the same callback.
pub fn radio_group(
    element: Div,
    options: Vec<RadioOption>,
    ring: Hsla,
    select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let enabled: Rc<[(usize, FocusHandle)]> = options
        .iter()
        .enumerate()
        .filter_map(|(index, option)| Some((index, option.focus.clone()?)))
        .collect();
    let tab_stop = enabled
        .iter()
        .find(|(index, _)| options[*index].checked)
        .or_else(|| enabled.first())
        .map(|(index, _)| *index);
    let select = Rc::new(select);

    element
        .key_context(RADIO_GROUP)
        .on_action({
            let (enabled, select) = (enabled.clone(), select.clone());
            move |_: &PreviousRadioOption, window, cx| {
                move_to_option(&enabled, false, &*select, window, cx);
            }
        })
        .on_action({
            let (enabled, select) = (enabled.clone(), select.clone());
            move |_: &NextRadioOption, window, cx| {
                move_to_option(&enabled, true, &*select, window, cx);
            }
        })
        .children(options.into_iter().enumerate().map(|(index, option)| {
            let toggled = if option.checked { Toggled::True } else { Toggled::False };
            let element = option.element.role(Role::RadioButton).aria_toggled(toggled);
            let Some(focus) = option.focus else {
                return element;
            };
            let focus = focus.tab_stop(tab_stop == Some(index));
            let select = select.clone();
            super::control(element, &focus, ring).on_click(move |_, window, cx| {
                window.focus(&focus, cx);
                select(index, window, cx);
            })
        }))
}

fn move_to_option(
    enabled: &[(usize, FocusHandle)],
    forward: bool,
    select: &impl Fn(usize, &mut Window, &mut App),
    window: &mut Window,
    cx: &mut App,
) {
    let Some(current) = enabled.iter().position(|(_, handle)| handle.is_focused(window)) else {
        cx.propagate();
        return;
    };
    let next = if forward {
        (current + 1) % enabled.len()
    } else {
        (current + enabled.len() - 1) % enabled.len()
    };
    let (index, focus) = &enabled[next];
    window.focus(focus, cx);
    select(*index, window, cx);
}
