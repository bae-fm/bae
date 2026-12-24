//! The counter of a debug build and what tests read from it.

use std::{
    any::type_name,
    cell::RefCell,
    collections::{BTreeMap, HashMap},
    mem,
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

/// What the windows drew since the last [`ViewWorkCounter::take`].
#[derive(Default)]
struct Recorded {
    windows: HashMap<WindowId, WindowWork>,
    /// How often each view rendered in the draw a window is making.
    current_draws: HashMap<WindowId, BTreeMap<EntityId, usize>>,
    check: Option<DrawCheck>,
}

/// Reads the windows' work at the end of each draw.
type DrawCheck = Box<dyn Fn(&HashMap<WindowId, WindowWork>)>;

#[derive(Clone, Default)]
pub struct ViewWorkCounter(Rc<RefCell<Recorded>>);

impl Global for ViewWorkCounter {}

impl ViewWorkCounter {
    pub fn install(cx: &mut App) -> Self {
        let counter = Self::default();
        cx.set_global(counter.clone());
        counter
    }

    pub fn take(&self) -> HashMap<WindowId, WindowWork> {
        mem::take(&mut *self.0.borrow_mut()).windows
    }

    /// Run `check` on the work counted so far at the end of each draw, until
    /// the next [`Self::take`]. GPUI's test context draws until no window asks
    /// for a draw, so a check that panics is what ends a test whose window
    /// draws without end.
    pub fn check_each_draw(&self, check: impl Fn(&HashMap<WindowId, WindowWork>) + 'static) {
        self.0.borrow_mut().check = Some(Box::new(check));
    }

    /// The name a view of `V` is counted under, without its type arguments.
    pub fn view_name<V: 'static>() -> &'static str {
        type_name::<V>().split('<').next().expect("a type name")
    }

    pub fn render<V: 'static>(window: &Window, cx: &Context<V>) {
        let Some(counter) = cx.try_global::<Self>() else { return };
        let mut recorded = counter.0.borrow_mut();
        let window = window.window_handle().window_id();
        let name = Self::view_name::<V>();
        let instance = cx.entity_id();
        let draw = recorded.current_draws.entry(window).or_default();
        let this_draw = draw.entry(instance).or_default();
        *this_draw += 1;
        let repeated = *this_draw > 1;
        let work = recorded.windows.entry(window).or_default();
        *work.renders.entry(name).or_default().entry(instance).or_default() += 1;
        if repeated {
            *work.repeated_renders.entry(name).or_default() += 1;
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
                    let mut recorded = counter.0.borrow_mut();
                    let window = window.window_handle().window_id();
                    recorded.windows.entry(window).or_default().draws += 1;
                    recorded.current_draws.remove(&window);
                    if let Some(check) = &recorded.check {
                        check(&recorded.windows);
                    }
                },
            )
            .absolute()
            .w(px(0.))
            .h(px(0.)),
        )
    }

    pub fn element(window: &Window, cx: &App, name: &'static str, work: ElementWork) {
        if let Some(counter) = cx.try_global::<Self>() {
            let mut recorded = counter.0.borrow_mut();
            let counted = recorded.windows.entry(window.window_handle().window_id()).or_default();
            *counted.element_work.entry((name, work)).or_default() += 1;
        }
    }

    pub fn callbacks(window: &Window, cx: &App, count: usize) {
        if count != 0 {
            if let Some(counter) = cx.try_global::<Self>() {
                counter
                    .0
                    .borrow_mut()
                    .windows
                    .entry(window.window_handle().window_id())
                    .or_default()
                    .callbacks += count;
            }
        }
    }
}
