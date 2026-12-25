//! The now playing bar's Queue button, which opens and closes the side pane and takes a drop of
//! albums or tracks.

use std::rc::Rc;

use bae_gpui_album_grid::AlbumDrag;
use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeIcon, GpuiWindowTheme, ThemeSize, ThemeSpace},
};
use bae_gpui_bae_kit_services::PlaybackStore;
use bae_gpui_bae_kit_views::{control::Control, view_work_counter::ViewWorkCounter, ButtonAction};
use bae_gpui_components::{GpuiIconButton, IconButtonLook};
use bae_gpui_library_kit::{Dropped, TrackDrag};
use bae_gpui_services::ui_store::UiStore;
use gpui::{
    div, App, AppContext, Context, DragMoveEvent, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, Styled, Window,
};

use crate::queue_add_badge::GpuiQueueAddBadge;

/// Queues what was dropped on the Queue button.
pub type DropOnQueue = Rc<dyn Fn(Dropped, &mut Window, &mut App)>;

/// The button, in the accent while the side pane shows, with the badge of the latest addition
/// over its corner.
pub(crate) struct GpuiQueueButton {
    ui: Entity<UiStore>,
    /// Whether the side pane showed at the last change of the store.
    presented: bool,
    /// Whether a drag of albums or tracks is over the button.
    targeted: bool,
    on_drop: DropOnQueue,
    badge: Entity<GpuiQueueAddBadge>,
    focus: FocusHandle,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
}

impl GpuiQueueButton {
    pub(crate) fn new(
        ui: Entity<UiStore>,
        store: &Entity<PlaybackStore>,
        on_drop: DropOnQueue,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&ui, |button, ui, cx| {
            let presented = ui.read(cx).side_pane().0;
            if button.presented != presented {
                button.presented = presented;
                cx.notify();
            }
        })
        .detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        let badge = cx.new(|cx| GpuiQueueAddBadge::new(store, strings.clone(), theme.clone(), cx));
        Self {
            presented: ui.read(cx).side_pane().0,
            ui,
            targeted: false,
            on_drop,
            badge,
            focus: cx.focus_handle(),
            theme,
            strings,
        }
    }

    /// The window reports each move of a drag to each element that asked for its kind, so the
    /// button says whether this one is over it.
    fn dragged<T>(&mut self, event: &DragMoveEvent<T>, cx: &mut Context<Self>) {
        let over = event.bounds.contains(&event.event.position);
        if self.targeted != over {
            self.targeted = over;
            cx.notify();
        }
    }

    fn take(&mut self, dropped: Dropped, window: &mut Window, cx: &mut Context<Self>) {
        self.targeted = false;
        (self.on_drop)(dropped, window, cx);
        cx.notify();
    }
}

impl Render for GpuiQueueButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let name = text!(strings, Localizable, "Queue").into_owned();
        let (ui, presented) = (self.ui.clone(), self.presented);
        let button = GpuiIconButton {
            control: Control::new("queue", name, &self.focus),
            icon: "list.svg",
            icon_size: GpuiThemeIcon::LARGE,
            help: None,
            value: None,
            // A drag that ended elsewhere leaves no target.
            look: IconButtonLook::DropTarget {
                active: presented,
                targeted: self.targeted && cx.has_active_drag(),
            },
            theme,
        }
        .element(
            ButtonAction::Press,
            move |_, cx| {
                ui.update(cx, |ui, cx| ui.set_side_pane_presented(!presented, cx));
            },
            cx,
        );
        div()
            .relative()
            .flex_none()
            .size(ThemeSize::HIT_TARGET)
            .on_drag_move::<AlbumDrag>(
                cx.listener(|button, event, _, cx| button.dragged(event, cx)),
            )
            .on_drag_move::<TrackDrag>(
                cx.listener(|button, event, _, cx| button.dragged(event, cx)),
            )
            .on_drop(cx.listener(|button, drag: &AlbumDrag, window, cx| {
                button.take(Dropped::Albums(drag.clone()), window, cx)
            }))
            .on_drop(cx.listener(|button, drag: &TrackDrag, window, cx| {
                button.take(Dropped::Tracks(drag.clone()), window, cx)
            }))
            .child(button)
            .child(
                direction
                    .inset_trailing(
                        div().absolute().top(-ThemeSpace::COMPACT),
                        -ThemeSpace::COMPACT,
                    )
                    .child(self.badge.clone()),
            )
    }
}
