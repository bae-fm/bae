//! The counting calls of a release build, which do nothing.

use gpui::{App, Context, InteractiveElement, ParentElement, Styled, Window};

use super::ElementWork;

/// A release build has no counter.
pub enum ViewWorkCounter {}

impl ViewWorkCounter {
    pub fn render<V: 'static>(_: &Window, _: &Context<V>) {}

    pub fn root<E>(root: E, _: &App) -> E
    where
        E: InteractiveElement + ParentElement + Styled,
    {
        root
    }

    pub fn element(_: &Window, _: &App, _: &'static str, _: ElementWork) {}
}
