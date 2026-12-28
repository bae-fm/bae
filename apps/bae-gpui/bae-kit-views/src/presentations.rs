//! The menus, popovers, sheets and alerts open over one window.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    diagnostics, strings::Strings, text, text_direction::TextDirection, theme::GpuiWindowTheme,
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, AnyView, App, AppContext, Bounds, Context, Entity,
    FocusHandle, Focusable, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Pixels,
    Render, SharedString, Styled, Subscription, WeakEntity, Window,
};

use crate::{
    control::Control, focus, modal_overlay, popover, AlertButtonRole, GpuiAlert, GpuiAlertButton,
    GpuiCheckbox, GpuiErrorDetails, GpuiErrorDetailsText, GpuiMenu, MenuEvent, MenuRequest,
    PopoverPlacement,
};

/// What a menu line, an alert's button or a sheet's Escape does in its window.
pub type WindowAction = Rc<dyn Fn(&mut Window, &mut App)>;

/// One entry of a window's stack.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PresentationId(u64);

/// A popover to open beside a control.
pub struct PopoverRequest {
    pub anchor: Bounds<Pixels>,
    pub placement: PopoverPlacement,
    pub width: Pixels,
    pub flush: bool,
    pub content: AnyView,
    /// The control of the content that takes the keys.
    pub focus: FocusHandle,
}

/// Builds a sheet's face on each draw of the stack. The face is told whether
/// another sheet or an alert covers it, so that it dims itself.
pub type SheetFace = Rc<dyn Fn(bool, &mut Window, &mut App) -> AnyElement>;

/// A sheet to open over the window.
pub struct SheetRequest {
    pub face: SheetFace,
    /// The control that takes the keys first.
    pub focus: FocusHandle,
    /// What Escape does, when the sheet has a way to cancel.
    pub cancel: Option<WindowAction>,
    /// Whether the sheet dims the window when no sheet is under it.
    pub scrim: bool,
    /// Whether the sheet is independent of the other sheets, as the side-pause card is: none
    /// under it opened it and it opens none, so closing one under it leaves it open, and
    /// closing it leaves those over it open.
    pub independent: bool,
}

/// A sheet that an entity draws, which the entity keeps to close it.
#[derive(Clone)]
pub struct EntitySheet {
    stack: WeakEntity<Presentations>,
    id: PresentationId,
}

impl EntitySheet {
    /// Open over `stack`'s window the sheet that `sheet` draws with `face`,
    /// with the keys on `focus`. The action `face` is given, which Escape also
    /// runs, calls `cancel` on the sheet.
    pub fn open<T: 'static>(
        stack: &Entity<Presentations>,
        sheet: &Entity<T>,
        focus: FocusHandle,
        face: fn(&T, &Entity<T>, &WindowAction, bool, &App) -> AnyElement,
        cancel: fn(&mut T, &mut Window, &mut Context<T>),
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let face = move |sheet: &T,
                         entity: &Entity<T>,
                         close: &WindowAction,
                         covered,
                         _: &Window,
                         cx: &App| { face(sheet, entity, close, covered, cx) };
        Self::open_in_window(stack, sheet, focus, face, cancel, window, cx)
    }

    /// [Self::open] for a sheet whose face reads the window, as one sized to it does.
    pub fn open_in_window<T: 'static>(
        stack: &Entity<Presentations>,
        sheet: &Entity<T>,
        focus: FocusHandle,
        face: impl Fn(&T, &Entity<T>, &WindowAction, bool, &Window, &App) -> AnyElement + 'static,
        cancel: fn(&mut T, &mut Window, &mut Context<T>),
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let weak = sheet.downgrade();
        let cancel: WindowAction = Rc::new(move |window, cx| {
            // A released sheet has closed already.
            weak.update_unless_released(cx, |sheet, cx| cancel(sheet, window, cx));
        });
        let shown = sheet.clone();
        let close = cancel.clone();
        let face: SheetFace = Rc::new(move |covered, window, cx| {
            face(shown.read(cx), &shown, &close, covered, window, cx)
        });
        let request =
            SheetRequest { face, focus, cancel: Some(cancel), scrim: true, independent: false };
        let id = stack.update(cx, |stack, cx| stack.open_sheet(request, window, cx));
        Self { stack: stack.downgrade(), id }
    }

    /// Whether the sheet is still in its window's stack.
    pub fn is_open(&self, cx: &App) -> bool {
        self.stack.upgrade().is_some_and(|stack| stack.read(cx).is_open(self.id))
    }

    pub fn withdraw(&self, window: &mut Window, cx: &mut App) {
        if let Some(stack) = self.stack.upgrade() {
            stack.update(cx, |stack, cx| stack.withdraw(self.id, window, cx));
        }
    }
}

/// An alert to open over the window.
pub struct AlertRequest {
    pub title: SharedString,
    pub message: Option<SharedString>,
    pub details: Option<GpuiErrorDetailsText>,
    pub suppression: Option<AlertSuppression>,
    /// The first button, which is the default.
    pub first_answer: AlertAnswer,
    /// The buttons after the first, with Cancel last.
    pub other_answers: Vec<AlertAnswer>,
    /// Whether the alert states a failure, which the person must see: when the
    /// sheet under it closes, it stays, where another alert answers as
    /// cancelled.
    pub states_failure: bool,
}

impl AlertRequest {
    /// The alert's buttons in their order.
    fn answers(&self) -> impl Iterator<Item = &AlertAnswer> {
        std::iter::once(&self.first_answer).chain(&self.other_answers)
    }

    /// An alert that asks before an action: `label` runs `act`, and Cancel does nothing.
    pub fn confirmation(
        title: SharedString,
        message: Option<SharedString>,
        label: SharedString,
        role: AlertButtonRole,
        strings: &Strings,
        act: WindowAction,
    ) -> Self {
        let cancel = AlertAnswer::cancel(Rc::new(|_, _| ()), strings);
        Self {
            title,
            message,
            details: None,
            suppression: None,
            first_answer: AlertAnswer { label, role, choose: act },
            other_answers: vec![cancel],
            states_failure: false,
        }
    }
}

/// One button of an alert. Choosing it closes the alert and then runs
/// `choose`.
pub struct AlertAnswer {
    pub label: SharedString,
    pub role: AlertButtonRole,
    pub choose: WindowAction,
}

impl AlertAnswer {
    /// An alert's *OK*, which runs `choose`.
    pub fn ok(role: AlertButtonRole, choose: WindowAction, strings: &Strings) -> Self {
        let label = text!(strings, Localizable, "OK").into_owned().into();
        Self { label, role, choose }
    }

    /// An alert's *Cancel*, which runs `choose`.
    pub fn cancel(choose: WindowAction, strings: &Strings) -> Self {
        let label = text!(strings, Localizable, "Cancel").into_owned().into();
        Self { label, role: AlertButtonRole::Cancel, choose }
    }
}

/// The box that stops an alert asking again. The answers read `checked`.
pub struct AlertSuppression {
    pub label: SharedString,
    pub checked: Entity<bool>,
}

struct OpenAlert {
    request: AlertRequest,
    answers: Vec<FocusHandle>,
    suppression: FocusHandle,
    copy: FocusHandle,
}

impl OpenAlert {
    /// What closing the alert unanswered answers: its Cancel button, or its
    /// only one.
    fn cancelled_answer(&self) -> Option<WindowAction> {
        let request = &self.request;
        request
            .answers()
            .find(|answer| answer.role == AlertButtonRole::Cancel)
            .or_else(|| request.other_answers.is_empty().then_some(&request.first_answer))
            .map(|answer| answer.choose.clone())
    }
}

enum Face {
    Menu { menu: Entity<GpuiMenu>, _events: Subscription },
    Popover(PopoverRequest),
    Sheet(SheetRequest),
    Alert(Rc<OpenAlert>),
}

struct Presented {
    id: PresentationId,
    /// Holds the focus of the entry's face, so Tab stays inside it.
    scope: FocusHandle,
    /// The control of the face that takes the keys first.
    keys: FocusHandle,
    invoker: Option<FocusHandle>,
    /// The control after the invoker, for when the invoker is gone.
    peer: Option<FocusHandle>,
    face: Face,
}

impl Presented {
    /// A menu or popover, which closes when the person turns elsewhere.
    fn transient(&self) -> bool {
        matches!(self.face, Face::Menu { .. } | Face::Popover(_))
    }

    fn modal(&self) -> bool {
        !self.transient()
    }

    fn states_failure(&self) -> bool {
        matches!(&self.face, Face::Alert(alert) if alert.request.states_failure)
    }
}

/// Opens the menu of the bar after the one the arrows left (true) or before it (false).
type BesideMenu = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// The key context of a menu, a sheet or an alert, which a window's shortcut
/// names to leave their keys to them.
pub const PRESENTED_CONTEXT: &str = "BaePresented";

/// A window's stack of presentations, drawn as the last child of its root.
/// Menus and popovers are always above the sheets and alerts.
pub struct Presentations {
    root: FocusHandle,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    bundled_fonts: bool,
    open: Vec<Presented>,
    next: u64,
    /// The control the keys last went back to, and where they go if it leaves the window.
    fallback: Option<(FocusHandle, FocusHandle)>,
    _window: [Subscription; 4],
}

impl Presentations {
    /// `root` is the focus handle of the window's root, which holds every
    /// control that can open a presentation.
    pub fn new(
        root: FocusHandle,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        bundled_fonts: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let activation = cx.observe_window_activation(window, |stack, window, cx| {
            if !window.is_window_active() {
                stack.dismiss_transient(window, cx);
            }
        });
        // GPUI also reports the bounds as a window takes or gives up the keys, so only a
        // window that moved or changed size closes what is open.
        let mut place = (window.bounds(), window.viewport_size());
        let bounds = cx.observe_window_bounds(window, move |stack, window, cx| {
            let now = (window.bounds(), window.viewport_size());
            if std::mem::replace(&mut place, now) != now {
                stack.dismiss_transient(window, cx);
            }
        });
        // The control with the keys can stop taking them, as when it leaves the window or is a
        // field that turns off, and keys reach a window, a sheet or an alert only while something
        // in it has them.
        let lost = cx.on_focus_lost(window, |stack, window, cx| {
            let lost = window.focused(cx);
            match stack.fallback.take().filter(|(returned, _)| lost.as_ref() == Some(returned)) {
                Some((_, then)) => stack.focus_survivor([Some(then)], window, cx),
                None => {
                    let under = window.focus_lost_restore_target(cx);
                    window.focus(under.as_ref().unwrap_or(&stack.root), cx);
                }
            }
        });
        // What is open ends with its window. A sheet's face holds its view, which may hold this
        // stack to open alerts over itself, so neither would be released otherwise.
        let id = window.window_handle().window_id();
        let stack = cx.weak_entity();
        let closed = cx.on_window_closed(move |cx, closed| {
            if closed == id {
                // A released stack holds nothing.
                stack.update_unless_released(cx, |stack, _| stack.open.clear());
            }
        });
        Self {
            root,
            theme,
            strings,
            bundled_fonts,
            open: Vec::new(),
            next: 0,
            fallback: None,
            _window: [activation, bounds, lost, closed],
        }
    }

    /// The reading direction of the words over this window.
    pub fn direction(&self, cx: &App) -> TextDirection {
        TextDirection::translated(self.strings.read(cx))
    }

    pub fn is_open(&self, id: PresentationId) -> bool {
        self.open.iter().any(|presented| presented.id == id)
    }

    /// Whether an alert is open over the window, which has the keys while it is.
    pub fn alert_is_open(&self) -> bool {
        self.open.iter().any(|presented| matches!(presented.face, Face::Alert(_)))
    }

    /// Whether a sheet or an alert covers the window.
    pub fn is_modal_open(&self) -> bool {
        self.open.iter().any(|presented| matches!(presented.face, Face::Sheet(_) | Face::Alert(_)))
    }

    /// Whether a menu, popover, sheet or alert is open over the window, above what the window
    /// draws.
    pub fn is_presenting(&self) -> bool {
        !self.open.is_empty()
    }

    /// The open menu of an entry, for a caller that shows it new lines.
    pub fn menu(&self, id: PresentationId) -> Option<Entity<GpuiMenu>> {
        self.open.iter().find(|presented| presented.id == id).and_then(|presented| match &presented
            .face
        {
            Face::Menu { menu, .. } => Some(menu.clone()),
            Face::Popover(_) | Face::Sheet(_) | Face::Alert(_) => None,
        })
    }

    pub fn open_menu(
        &mut self,
        request: MenuRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<PresentationId> {
        self.open_menu_in(request, None, window, cx)
    }

    /// Open one of a menu bar's menus. When the arrows leave it, the menu closes
    /// and `beside` opens the next one (true) or the one before (false).
    pub fn open_bar_menu(
        &mut self,
        request: MenuRequest,
        beside: BesideMenu,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<PresentationId> {
        self.open_menu_in(request, Some(beside), window, cx)
    }

    fn open_menu_in(
        &mut self,
        request: MenuRequest,
        beside: Option<BesideMenu>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<PresentationId> {
        if request.entries.is_empty() {
            diagnostics::warn_presentation("a menu with no lines");
            return None;
        }
        let (theme, strings) = (self.theme.clone(), self.strings.clone());
        let in_bar = beside.is_some();
        let menu = cx.new(|cx| {
            let menu = GpuiMenu::new(request, theme, strings, cx);
            if in_bar {
                menu.in_bar()
            } else {
                menu
            }
        });
        let id = self.next_id();
        let events = cx.subscribe_in(&menu, window, move |stack, _, event, window, cx| {
            stack.menu_event(id, event, window, cx);
            if let (MenuEvent::Beside(forward), Some(beside)) = (event, &beside) {
                let (forward, beside) = (*forward, beside.clone());
                window.defer(cx, move |window, cx| beside(forward, window, cx));
            }
        });
        let focus = menu.focus_handle(cx);
        self.push(id, Face::Menu { menu, _events: events }, &focus, window, cx);
        Some(id)
    }

    pub fn open_popover(
        &mut self,
        request: PopoverRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<PresentationId> {
        if request.anchor.size.width <= Pixels::ZERO || request.anchor.size.height <= Pixels::ZERO {
            diagnostics::warn_presentation("a popover with no control to stand beside");
            return None;
        }
        let id = self.next_id();
        let focus = request.focus.clone();
        self.push(id, Face::Popover(request), &focus, window, cx);
        Some(id)
    }

    pub fn open_sheet(
        &mut self,
        request: SheetRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> PresentationId {
        // A menu or popover closes before a modal opens over its window.
        self.dismiss_transient(window, cx);
        let id = self.next_id();
        let focus = request.focus.clone();
        self.push(id, Face::Sheet(request), &focus, window, cx);
        id
    }

    pub fn open_alert(
        &mut self,
        request: AlertRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> PresentationId {
        self.dismiss_transient(window, cx);
        let answers: Vec<_> = request.answers().map(|_| cx.focus_handle()).collect();
        // Space presses the focused button, so the keys start on one that
        // removes nothing when the alert has one.
        let first = request
            .answers()
            .position(|answer| answer.role != AlertButtonRole::Destructive)
            .unwrap_or(0);
        let focus = answers[first].clone().tab_stop(true);
        let alert = OpenAlert {
            request,
            answers,
            suppression: cx.focus_handle(),
            copy: cx.focus_handle().tab_stop(true),
        };
        let id = self.next_id();
        self.push(id, Face::Alert(Rc::new(alert)), &focus, window, cx);
        id
    }

    /// Have the keys go to `keys` once the entry `id` closes, in place of the
    /// control that opened it. An alert that states a failure and stays over
    /// the entry keeps them until the person answers it.
    pub fn return_keys_to(&mut self, id: PresentationId, keys: &FocusHandle) {
        match self.open.iter_mut().find(|presented| presented.id == id) {
            Some(presented) => presented.invoker = Some(keys.clone()),
            None => diagnostics::warn_presentation(&format!(
                "keys to give back from {id:?}, which is not open"
            )),
        }
    }

    /// Give the keys to `handle`, a control under this stack: now when nothing is open over the
    /// window, and as what is open closes otherwise. Returns the control that had them, or was
    /// to get them back.
    pub fn give_keys(
        &mut self,
        handle: FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<FocusHandle> {
        match self.open.first_mut() {
            Some(lowest) => {
                lowest.peer = None;
                lowest.invoker.replace(handle)
            }
            None => {
                let had = window.focused(cx);
                window.focus(&handle, cx);
                had
            }
        }
    }

    /// Close an entry, with the menus and popovers over it, and give the keys
    /// back to the control that opened it, or to the entry under it once that
    /// control left the window. A sheet also takes the sheets and
    /// alerts over it: an alert that states no failure answers as cancelled,
    /// and one that states a failure stays. An independent sheet
    /// ([SheetRequest::independent]) takes none and is not taken.
    pub fn withdraw(&mut self, id: PresentationId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(at) = self.open.iter().position(|presented| presented.id == id) else {
            return;
        };
        let top = self.open.last().map(|presented| presented.id);
        let mut over = self.open.split_off(at);
        let closing = over.remove(0);
        let sheet = matches!(&closing.face, Face::Sheet(request) if !request.independent);
        let mut kept: Vec<Presented> = Vec::new();
        let mut cancelled = Vec::new();
        for presented in over {
            match &presented.face {
                // With nothing kept under it, it was opened over what closes.
                Face::Menu { .. } | Face::Popover(_) if sheet || kept.is_empty() => {}
                Face::Sheet(request) if sheet && !request.independent => {}
                Face::Alert(alert) if sheet && !alert.request.states_failure => {
                    cancelled.extend(alert.cancelled_answer());
                }
                _ => kept.push(presented),
            }
        }
        let keys = (closing.invoker, closing.peer);
        self.settle_closed(top, kept, keys, cancelled, window, cx);
    }

    /// Sets whether the menu or popover that `opened` names is open. Closes it when `open` is
    /// false, and returns whether the caller is to open one: `open` is true and `opened` names
    /// none that is open. A control sends the other state than the one it drew, so a second
    /// press before the next draw asks for the same state again.
    pub fn set_open(
        &mut self,
        opened: Option<PresentationId>,
        open: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match opened.filter(|id| self.is_open(*id)) {
            Some(id) => {
                if !open {
                    self.withdraw(id, window, cx);
                }
                false
            }
            None => open,
        }
    }

    /// [`Self::set_open`] for the control `of`, one of several of which one has its menu or
    /// popover open at a time. `opened` names the control that opened the last one, and opening
    /// `of`'s closes another's.
    pub fn set_open_among<K: PartialEq>(
        &mut self,
        opened: Option<(K, PresentationId)>,
        of: K,
        open: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match opened {
            Some((other, id)) if other != of => {
                if open {
                    self.set_open(Some(id), false, window, cx);
                }
                open
            }
            opened => self.set_open(opened.map(|(_, id)| id), open, window, cx),
        }
    }

    /// Close each sheet, menu, popover and alert, as when what they are about
    /// goes away. An alert that states no failure answers as cancelled, and one
    /// that states a failure stays, with the keys that the lowest entry that
    /// closes would have given back.
    pub fn withdraw_all_but_failures(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(lowest) = self.open.iter().position(|presented| !presented.states_failure())
        else {
            return;
        };
        let top = self.open.last().map(|presented| presented.id);
        let mut over = self.open.split_off(lowest);
        let keys = (over[0].invoker.clone(), over[0].peer.clone());
        let mut kept = Vec::new();
        let mut cancelled = Vec::new();
        for presented in over.drain(..) {
            if presented.states_failure() {
                kept.push(presented);
            } else if let Face::Alert(alert) = &presented.face {
                cancelled.extend(alert.cancelled_answer());
            }
        }
        self.settle_closed(top, kept, keys, cancelled, window, cx);
    }

    /// After entries closed: put the `kept` entries back, give the keys to the
    /// lowest of them, or to `keys` when none stays, and run the `cancelled`
    /// answers. `top` was the last entry before the close.
    fn settle_closed(
        &mut self,
        top: Option<PresentationId>,
        mut kept: Vec<Presented>,
        (invoker, peer): (Option<FocusHandle>, Option<FocusHandle>),
        cancelled: Vec<WindowAction>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match kept.first_mut() {
            Some(lowest) => {
                lowest.invoker = invoker;
                lowest.peer = peer;
                self.open.extend(kept);
                if let Some(presented) = self.open.last().filter(|last| Some(last.id) != top) {
                    window.focus(&presented.keys, cx);
                }
            }
            None => {
                self.fallback = invoker.clone().zip(peer.clone());
                self.focus_survivor([invoker, peer], window, cx);
            }
        }
        // The answers run from the top alert down.
        for choose in cancelled.into_iter().rev() {
            window.defer(cx, move |window, cx| choose(window, cx));
        }
        cx.notify();
    }

    /// Give the keys to the first of `candidates` that is still in the top entry, or in the
    /// window when nothing is open over it, and else to the top entry.
    fn focus_survivor<const N: usize>(
        &self,
        candidates: [Option<FocusHandle>; N],
        window: &mut Window,
        cx: &mut App,
    ) {
        let top = self.open.last();
        let within = top.map_or(&self.root, |presented| &presented.scope);
        let survivor = candidates.into_iter().flatten().find(|handle| {
            within.contains(handle, window) && !focus::is_leaving(handle, window, cx)
        });
        // A control that turned off without the keys takes none, so its entry's layer does.
        let under = top.map_or(&self.root, |presented| {
            if presented.scope.contains(&presented.keys, window) {
                &presented.keys
            } else {
                &presented.scope
            }
        });
        window.focus(survivor.as_ref().unwrap_or(under), cx);
    }

    fn dismiss_transient(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(lowest) = self.open.iter().find(|presented| presented.transient()) {
            self.withdraw(lowest.id, window, cx);
        }
    }

    fn next_id(&mut self) -> PresentationId {
        self.next += 1;
        PresentationId(self.next)
    }

    fn push(
        &mut self,
        id: PresentationId,
        face: Face,
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let invoker = window.focused(cx);
        let peer = invoker.as_ref().and_then(|invoker| {
            window.focus_next(cx);
            let next = window.focused(cx).filter(|next| next != invoker);
            window.focus(invoker, cx);
            next
        });
        let keys = focus.clone();
        self.open.push(Presented { id, scope: cx.focus_handle(), keys, invoker, peer, face });
        window.focus(focus, cx);
        cx.notify();
    }

    fn menu_event(
        &mut self,
        id: PresentationId,
        event: &MenuEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(invoker) =
            self.open.iter().find(|presented| presented.id == id).map(|p| p.invoker.clone())
        else {
            return;
        };
        // A menu whose control left the window names a target that is gone.
        let stale = invoker.is_some_and(|invoker| !self.root.contains(&invoker, window));
        self.withdraw(id, window, cx);
        if let MenuEvent::Chosen(action) = event {
            if stale {
                diagnostics::warn_stale_menu_choice(id);
            } else {
                let action = action.clone();
                window.defer(cx, move |window, cx| action(window, cx));
            }
        }
    }

    /// Close an alert and run the answer the person chose, once.
    fn answer(
        &mut self,
        id: PresentationId,
        choose: &WindowAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.is_open(id) {
            return;
        }
        self.withdraw(id, window, cx);
        let choose = choose.clone();
        window.defer(cx, move |window, cx| choose(window, cx));
    }

    /// Close a menu or popover whose control is no longer in the window.
    fn check_anchors(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let gone = self.open.iter().find(|presented| {
            presented.transient()
                && presented
                    .invoker
                    .as_ref()
                    .is_some_and(|invoker| !self.root.contains(invoker, window))
        });
        if let Some(gone) = gone {
            self.withdraw(gone.id, window, cx);
        }
    }

    fn alert_face(
        &self,
        id: PresentationId,
        alert: &OpenAlert,
        dimmed: bool,
        cx: &mut Context<Self>,
    ) -> GpuiAlert {
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let copy_label = text!(strings, Localizable, "Copy details").into_owned();
        let request = &alert.request;
        let details = request.details.clone().map(|text| GpuiErrorDetails {
            text,
            copy_label: copy_label.into(),
            copy_focus: alert.copy.clone(),
            direction: TextDirection::translated(strings),
        });
        let suppression = request.suppression.as_ref().map(|suppression| {
            let checked = suppression.checked.clone();
            let on = *checked.read(cx);
            let change = cx.listener(move |_, on: &bool, _, cx| {
                checked.update(cx, |checked, cx| {
                    *checked = *on;
                    cx.notify();
                });
                cx.notify();
            });
            GpuiCheckbox {
                control: Control::new(
                    "alert-suppression",
                    suppression.label.clone(),
                    &alert.suppression,
                ),
                checked: on,
                alert: true,
                theme,
            }
            .on_change(change, cx)
        });
        let actions = request
            .answers()
            .zip(&alert.answers)
            .enumerate()
            .map(|(index, (answer, focus))| {
                let choose = answer.choose.clone();
                let press = cx.listener(move |stack, _: &(), window, cx| {
                    stack.answer(id, &choose, window, cx)
                });
                GpuiAlertButton::new(
                    Control::new(("alert-answer", index), answer.label.clone(), focus),
                    answer.role,
                    move |window, cx| press(&(), window, cx),
                )
            })
            .collect();
        GpuiAlert {
            theme,
            title: request.title.clone(),
            message: request.message.clone(),
            spinner: false,
            details,
            suppression,
            actions,
            bundled_fonts: self.bundled_fonts,
            dimmed,
        }
    }

    fn layer(&self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let presented = &self.open[index];
        let id = presented.id;
        let withdraw = cx.listener(move |stack, _: &(), window, cx| stack.withdraw(id, window, cx));
        // A menu answers Escape itself, one level at a time, and an alert
        // presses its Cancel button.
        let escape: Option<WindowAction> = match &presented.face {
            Face::Menu { .. } | Face::Alert(_) => None,
            Face::Popover(_) => Some(Rc::new(move |window, cx| withdraw(&(), window, cx))),
            Face::Sheet(request) => request.cancel.clone(),
        };
        let scope = presented.scope.clone();
        let layer = focus::keep_tab_inside(
            div().id(("presentation", presented.id.0)).absolute().inset_0().track_focus(&scope),
            &scope,
        );
        let layer = focus::press_default_on_return(layer, &scope)
            // A menu, a sheet and an alert keep their keys from the window's shortcuts.
            .when(!matches!(presented.face, Face::Popover(_)), |layer| {
                layer.key_context(PRESENTED_CONTEXT)
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                    if let Some(escape) = &escape {
                        escape(window, cx);
                        cx.stop_propagation();
                    }
                }
            });
        // A press outside a menu or popover closes it and does nothing else.
        let outside = cx.listener(move |stack, _: &gpui::MouseDownEvent, window, cx| {
            cx.stop_propagation();
            stack.withdraw(id, window, cx);
        });
        let first = !self.open[..index].iter().any(Presented::modal);
        match &presented.face {
            Face::Menu { menu, .. } => {
                layer.occlude().on_any_mouse_down(outside).child(menu.clone())
            }
            Face::Popover(request) => layer.occlude().on_any_mouse_down(outside).child(
                popover::anchored_popover(request, self.direction(cx), self.theme.read(cx).theme()),
            ),
            Face::Sheet(request) => {
                let covered = self.open[index + 1..].iter().any(Presented::modal);
                let theme = self.theme.read(cx).theme();
                let face = (request.face)(covered, window, cx);
                layer.child(modal_overlay(face, theme, request.scrim && first, window))
            }
            Face::Alert(alert) => layer.child(self.alert_face(id, alert, first, cx)),
        }
    }
}

impl Render for Presentations {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::view_work_counter::ViewWorkCounter::render(window, cx);
        if self.open.iter().any(Presented::transient) {
            cx.on_next_frame(window, Self::check_anchors);
        }
        let layers: Vec<_> =
            (0..self.open.len()).map(|index| self.layer(index, window, cx)).collect();
        // With nothing open the stack takes no part of the window.
        let stack = if layers.is_empty() { div() } else { div().absolute().inset_0() };
        stack.children(layers)
    }
}
