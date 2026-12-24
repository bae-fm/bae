use std::{collections::HashMap, rc::Rc};

use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, ThemeOpacity},
};
use gpui::{
    prelude::FluentBuilder, AnyElement, App, Div, ElementId, FocusHandle, InteractiveElement,
    ParentElement, Role, SharedString, StatefulInteractiveElement, Styled, Toggled, Window,
};

use crate::{
    control::{Control, OnReturn},
    shot_elements::{self, Role as ShotRole, Semantics},
};

/// One option's stable ID, display name and availability.
#[derive(Clone)]
pub struct Choice {
    pub id: SharedString,
    pub label: SharedString,
    pub enabled: bool,
}

impl Choice {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), enabled: true }
    }
}

/// The shared selection and keyboard behavior of an exclusive set of choices.
pub struct ChoiceGroup {
    pub id: ElementId,
    /// The accessible name. An empty string leaves the group unnamed.
    pub label: SharedString,
    pub selected: Option<SharedString>,
    pub enabled: bool,
    pub direction: TextDirection,
    pub theme: GpuiTheme,
}

impl ChoiceGroup {
    pub fn element(
        self,
        layout: Div,
        choices: Vec<Choice>,
        draw: impl Fn(usize, &Choice, bool) -> Div,
        change: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let focus = window.use_keyed_state(self.id.clone(), cx, |_, _| {
            HashMap::<SharedString, FocusHandle>::new()
        });
        let tab_stop = choices
            .iter()
            .position(|choice| choice.enabled && self.selected.as_ref() == Some(&choice.id))
            .or_else(|| choices.iter().position(|choice| choice.enabled));
        let stops = focus.update(cx, |focus, cx| {
            focus.retain(|id, _| choices.iter().any(|choice| &choice.id == id));
            choices
                .iter()
                .map(|choice| {
                    focus.entry(choice.id.clone()).or_insert_with(|| cx.focus_handle()).clone()
                })
                .collect::<Vec<_>>()
        });
        let change = Rc::new(change);
        let children = choices
            .iter()
            .zip(&stops)
            .enumerate()
            .map(|(index, (choice, focus))| {
                let selected = self.selected.as_ref() == Some(&choice.id);
                let control = Control::new(choice.id.clone(), choice.label.clone(), focus)
                    .enabled(self.enabled && choice.enabled)
                    .tab_stop(Some(index) == tab_stop);
                let view = control
                    .element(draw(index, choice, selected), Role::RadioButton, self.theme)
                    .aria_toggled(if selected { Toggled::True } else { Toggled::False })
                    .aria_position_in_set(index + 1)
                    .aria_size_of_set(choices.len());
                let mut semantics = Semantics::new(ShotRole::Radio, "RadioButton");
                semantics.label = Some(choice.label.to_string());
                semantics.selected = Some(selected);
                semantics.enabled = control.enabled;
                let change = change.clone();
                let id = choice.id.clone();
                control
                    .action(view, OnReturn::PassOn, move |window, cx| {
                        if !selected {
                            change(&id, window, cx);
                        }
                    })
                    .observed(semantics, cx)
            })
            .collect::<Vec<_>>();
        let rtl = self.direction.is_rtl();
        let enabled = self.enabled;
        let label = (!self.label.is_empty()).then(|| self.label.clone());
        let group = layout
            .id(self.id)
            .role(Role::RadioGroup)
            .when_some(label.clone(), |group, label| group.aria_label(label))
            .when(!enabled, |view| view.opacity(ThemeOpacity::OFF))
            .when(enabled, |view| {
                view.on_key_down(move |event, window, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    let step = match event.keystroke.key.as_str() {
                        "up" => -1,
                        "down" => 1,
                        "left" => {
                            if rtl {
                                1
                            } else {
                                -1
                            }
                        }
                        "right" => {
                            if rtl {
                                -1
                            } else {
                                1
                            }
                        }
                        _ => return,
                    };
                    let Some(index) = stops.iter().position(|focus| focus.is_focused(window))
                    else {
                        return;
                    };
                    let len = choices.len() as isize;
                    let next = (1..=len)
                        .map(|offset| (index as isize + step * offset).rem_euclid(len) as usize)
                        .find(|&index| choices[index].enabled);
                    if let Some(next) = next {
                        window.focus(&stops[next], cx);
                        if self.selected.as_ref() != Some(&choices[next].id) {
                            change(&choices[next].id, window, cx);
                        }
                        cx.stop_propagation();
                    }
                })
            })
            .children(children);
        let mut semantics = Semantics::new(ShotRole::Other, "RadioGroup");
        semantics.label = label.map(|label| label.to_string());
        semantics.enabled = enabled;
        shot_elements::observed(
            crate::control::ControlElement::state(group, enabled),
            semantics,
            cx,
        )
    }
}
