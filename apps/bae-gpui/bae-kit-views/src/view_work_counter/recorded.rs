//! The counter of a debug build and what tests read from it.

use std::{
    any::type_name,
    cell::RefCell,
    collections::{BTreeMap, HashMap},
    rc::Rc,
};

use gpui::{
    canvas, px, App, Context, EntityId, Global, InteractiveElement, ParentElement, Styled, Window,
    WindowId,
};

use super::ElementWork;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct WindowWork {
    pub draws: usize,
    pub callbacks: usize,
    pub renders: BTreeMap<&'static str, BTreeMap<EntityId, usize>>,
    pub element_work: BTreeMap<(&'static str, ElementWork), usize>,
    pub repeated_renders: BTreeMap<&'static str, usize>,
}

#[derive(Default)]
struct RecordedWindow {
    work: WindowWork,
    current_draw: BTreeMap<EntityId, usize>,
}

#[derive(Clone, Default)]
pub struct ViewWorkCounter(Rc<RefCell<HashMap<WindowId, RecordedWindow>>>);

impl Global for ViewWorkCounter {}

impl ViewWorkCounter {
    pub fn install(cx: &mut App) -> Self {
        let counter = Self::default();
        cx.set_global(counter.clone());
        counter
    }

    pub fn take(&self) -> HashMap<WindowId, WindowWork> {
        self.0.borrow_mut().drain().map(|(id, counts)| (id, counts.work)).collect()
    }

    /// The name a view of `V` is counted under, without its type arguments.
    pub fn view_name<V: 'static>() -> &'static str {
        type_name::<V>().split('<').next().expect("a type name")
    }

    pub fn render<V: 'static>(window: &Window, cx: &Context<V>) {
        let Some(counter) = cx.try_global::<Self>() else { return };
        let mut windows = counter.0.borrow_mut();
        let counts = windows.entry(window.window_handle().window_id()).or_default();
        let name = Self::view_name::<V>();
        let instance = cx.entity_id();
        *counts.work.renders.entry(name).or_default().entry(instance).or_default() += 1;
        let this_draw = counts.current_draw.entry(instance).or_default();
        *this_draw += 1;
        if *this_draw > 1 {
            *counts.work.repeated_renders.entry(name).or_default() += 1;
        }
    }

    /// Add an uncached paint marker to the window's root.
    pub fn root<E>(root: E, cx: &App) -> E
    where
        E: InteractiveElement + ParentElement + Styled,
    {
        let Some(counter) = cx.try_global::<Self>().cloned() else { return root };
        root.child(
            canvas(
                |_, _, _| (),
                move |_, (), window, _| {
                    let mut windows = counter.0.borrow_mut();
                    let counts = windows.entry(window.window_handle().window_id()).or_default();
                    counts.work.draws += 1;
                    counts.current_draw.clear();
                },
            )
            .absolute()
            .w(px(0.))
            .h(px(0.)),
        )
    }

    pub fn element(window: &Window, cx: &App, name: &'static str, work: ElementWork) {
        if let Some(counter) = cx.try_global::<Self>() {
            let mut windows = counter.0.borrow_mut();
            let window = windows.entry(window.window_handle().window_id()).or_default();
            *window.work.element_work.entry((name, work)).or_default() += 1;
        }
    }

    pub fn callbacks(window: &Window, cx: &App, count: usize) {
        if count != 0 {
            if let Some(counter) = cx.try_global::<Self>() {
                counter
                    .0
                    .borrow_mut()
                    .entry(window.window_handle().window_id())
                    .or_default()
                    .work
                    .callbacks += count;
            }
        }
    }
}
