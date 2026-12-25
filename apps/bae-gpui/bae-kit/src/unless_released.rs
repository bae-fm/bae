//! Updates of views and windows that may be gone by the call.
//!
//! A view can be released before a call reaches it. A task or a callback can
//! end after its view, and GPUI gives mouse events and screen reader requests to
//! the listeners of the last drawn frame until it draws the next one. Such an
//! update changes nothing and logs what it skipped.

use std::any::type_name;
use std::panic::Location;

use gpui::{AnyWindowHandle, App, AppContext, Context, WeakEntity, Window, WindowHandle};

/// The update of a weakly held view or model that may be released.
pub trait UpdateUnlessReleased<T> {
    /// Runs `update` on the entity, or logs its type when it is released.
    fn update_unless_released(
        &self,
        cx: &mut impl AppContext,
        update: impl FnOnce(&mut T, &mut Context<T>),
    );

    /// Runs `update` on the entity with the window that draws it, or logs its
    /// type when the entity is released or has no window.
    fn update_in_unless_released(
        &self,
        cx: &mut impl AppContext,
        update: impl FnOnce(&mut T, &mut Window, &mut Context<T>),
    );
}

impl<T: 'static> UpdateUnlessReleased<T> for WeakEntity<T> {
    #[track_caller]
    fn update_unless_released(
        &self,
        cx: &mut impl AppContext,
        update: impl FnOnce(&mut T, &mut Context<T>),
    ) {
        let caller = Location::caller();
        if let Err(error) = self.update(cx, update) {
            log_skipped::<T>(&error, caller);
        }
    }

    #[track_caller]
    fn update_in_unless_released(
        &self,
        cx: &mut impl AppContext,
        update: impl FnOnce(&mut T, &mut Window, &mut Context<T>),
    ) {
        let caller = Location::caller();
        if let Err(error) = self.update_in(cx, update) {
            log_skipped::<T>(&error, caller);
        }
    }
}

fn log_skipped<T>(error: &impl std::fmt::Display, caller: &Location<'_>) {
    tracing::debug!(%error, %caller, "Skipped an update of {}", type_name::<T>());
}

/// The update of a window that may be closed.
pub trait UpdateUnlessClosed {
    /// Runs `update` in the window, or logs the call when the window is closed.
    fn update_unless_closed(
        &self,
        cx: &mut impl AppContext,
        update: impl FnOnce(&mut Window, &mut App),
    );
}

impl UpdateUnlessClosed for AnyWindowHandle {
    #[track_caller]
    fn update_unless_closed(
        &self,
        cx: &mut impl AppContext,
        update: impl FnOnce(&mut Window, &mut App),
    ) {
        let caller = Location::caller();
        if let Err(error) = self.update(cx, |_, window, cx| update(window, cx)) {
            tracing::debug!(%error, %caller, "Skipped a window update");
        }
    }
}

impl<V: 'static> UpdateUnlessClosed for WindowHandle<V> {
    #[track_caller]
    fn update_unless_closed(
        &self,
        cx: &mut impl AppContext,
        update: impl FnOnce(&mut Window, &mut App),
    ) {
        AnyWindowHandle::from(*self).update_unless_closed(cx, update);
    }
}
