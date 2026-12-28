//! An open menu: its faces, its highlight and its keys.

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeRadius, ThemeSpace,
    },
};
use gpui::{
    anchored, deferred, div, point, prelude::FluentBuilder, px, size, Anchor, AnyElement, App,
    Bounds, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Pixels, Point, Render, RenderOnce, Role,
    ScrollHandle, SharedString, Stateful, StatefulInteractiveElement, Styled, Subscription, Task,
    Window,
};

use crate::{
    focus::{ConfirmControl, FocusNext, FocusPrevious},
    menu_line::{line_height, menu_line, words_inset, LineLook, MenuLine},
    modal_overlay::raised_shadow,
    ButtonSize, MenuEntry, MenuSubmenu, WindowAction,
};

/// The room a face keeps from the window's edges.
const WINDOW_MARGIN: Pixels = px(4.);
const TYPING_PAUSE: Duration = Duration::from_secs(1);

/// What a menu's face is for, which sets how its lines end.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MenuKind {
    /// A menu of commands.
    Menu,
    /// The choices of a pop-up.
    PopUp,
}

/// Where a menu opens, in the window's coordinates.
#[derive(Clone, Copy)]
pub enum MenuPlacement {
    /// Under a button, their leading edges together.
    Below(Bounds<Pixels>),
    /// Under a button, their trailing edges together.
    UnderTrailing(Bounds<Pixels>),
    /// Over a pop-up, the chosen line on the button's line and its words over
    /// the value, which starts `inset` into the button.
    Over { anchor: Bounds<Pixels>, inset: Pixels, chosen: Option<usize> },
    /// At the pointer.
    At(Point<Pixels>),
}

/// A menu to open.
pub struct MenuRequest {
    pub entries: Vec<MenuEntry>,
    pub kind: MenuKind,
    pub placement: MenuPlacement,
    /// The line the menu opens with the highlight on.
    pub highlighted: Option<usize>,
}

/// What a menu asks of the stack that shows it.
pub enum MenuEvent {
    Dismissed,
    /// The person picked a line, whose action runs once the menu has closed.
    Chosen(WindowAction),
    /// A menu bar's menu asks for its neighbour: the next one when true, in the
    /// reading direction, or the one before.
    Beside(bool),
}

/// The letters typed to find a line since the last pause.
struct Typed {
    words: String,
    last_at: Instant,
}

struct Level {
    entries: Rc<[MenuEntry]>,
    highlighted: Option<usize>,
    /// The level had a highlight, or a key or a screen reader moved into it, and no line of it
    /// can be chosen, so the first line that can be takes the highlight when it arrives.
    awaits_first: bool,
    scroll: ScrollHandle,
    /// The line of the level before that opened this one.
    opened_from: usize,
}

impl Level {
    fn new(entries: Rc<[MenuEntry]>, highlighted: Option<usize>, opened_from: usize) -> Self {
        let scroll = ScrollHandle::new();
        if let Some(row) = highlighted {
            scroll.scroll_to_item(row);
        }
        Self { entries, highlighted, awaits_first: false, scroll, opened_from }
    }

    /// Show new lines, keeping the highlight on its line while that line can still be chosen,
    /// wherever it moves.
    fn replace(&mut self, entries: Rc<[MenuEntry]>) {
        if self.highlighted.is_some() && !entries.iter().any(MenuEntry::is_choosable) {
            self.awaits_first = true;
        }
        let highlighted = self.highlighted.and_then(|row| self.entries[row].id());
        self.highlighted = highlighted.and_then(|id| {
            entries.iter().position(|entry| entry.id() == Some(id) && entry.is_choosable())
        });
        self.entries = entries;
        if self.awaits_first {
            self.highlight_first();
        }
    }

    fn submenu(&self, row: usize) -> Option<&MenuSubmenu> {
        match self.entries.get(row) {
            Some(MenuEntry::Submenu(submenu)) => Some(submenu),
            _ => None,
        }
    }

    fn highlight(&mut self, row: usize) {
        self.highlighted = Some(row);
        self.scroll.scroll_to_item(row);
    }

    /// Move to the next line that can be chosen, wrapping at either end.
    fn step(&mut self, forward: bool) {
        let count = self.entries.len();
        // The lines of an open menu can all go, as when its sources answer with none.
        let Some(last) = count.checked_sub(1) else { return };
        let mut row = self.highlighted.unwrap_or(if forward { last } else { 0 });
        for _ in 0..count {
            row = if forward { (row + 1) % count } else { (row + count - 1) % count };
            if self.entries[row].is_choosable() {
                self.highlight(row);
                return;
            }
        }
    }

    /// Highlight the first line that can be chosen, now or when one arrives.
    fn highlight_first(&mut self) {
        let first = self.entries.iter().position(MenuEntry::is_choosable);
        self.awaits_first = first.is_none();
        if let Some(row) = first {
            self.highlight(row);
        }
    }

    fn last_choosable(&self) -> Option<usize> {
        self.entries.iter().rposition(MenuEntry::is_choosable)
    }

    /// The first line that takes a choice and whose words start with `typed`, past the
    /// direction marks of a translated title, which nobody types.
    fn starting_with(&self, typed: &str) -> Option<usize> {
        self.entries.iter().position(|entry| {
            entry.is_choosable()
                && entry.title().is_some_and(|title| {
                    TextDirection::without_isolates(title).to_lowercase().starts_with(typed)
                })
        })
    }
}

/// A menu's face: the raised colour with a hairline edge.
fn menu_face(depth: usize, theme: GpuiTheme) -> Stateful<Div> {
    GpuiThemeTextStyle::BODY
        .styled_div(true)
        .id(("menu-face", depth))
        .debug_selector(move || format!("menu-face-{depth}"))
        .role(Role::Menu)
        .occlude()
        .whitespace_nowrap()
        .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
        .bg(theme.surfaces().elevated)
        .border_1()
        .border_color(theme.color(GpuiThemeColor::HAIRLINE_STRONG))
        .rounded(ThemeRadius::CARD)
        .shadow(raised_shadow(theme))
        // The border takes a point of the padding around the lines.
        .p(ThemeSpace::COMPACT - px(1.))
}

/// A menu's face drawn in place, as it is while open.
#[derive(IntoElement)]
pub struct GpuiMenuInPlace {
    pub entries: Vec<MenuEntry>,
    pub highlighted: Option<usize>,
    pub kind: MenuKind,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiMenuInPlace {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let look = LineLook { theme: self.theme, kind: self.kind, direction, strings };
        let lines: Vec<AnyElement> = self
            .entries
            .iter()
            .enumerate()
            .map(|(row, entry)| {
                let highlighted = self.highlighted == Some(row);
                match menu_line(row, entry, highlighted, false, &look, cx) {
                    MenuLine::Text(element) => element,
                    MenuLine::Control { view, enabled, submenu, semantics } => {
                        MenuLine::finish(view, enabled, submenu, semantics, cx)
                    }
                }
            })
            .collect();
        menu_face(0, self.theme).flex().flex_col().children(lines)
    }
}

/// An open menu and the submenus open from it.
pub struct GpuiMenu {
    levels: Vec<Level>,
    kind: MenuKind,
    placement: MenuPlacement,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    focus: FocusHandle,
    /// The menu is one of a menu bar's, whose other menus its arrows reach.
    in_bar: bool,
    typed: Option<Typed>,
    /// The wait before a submenu under the pointer opens.
    hover: Option<Task<()>>,
    _theme_changes: Subscription,
}

impl EventEmitter<MenuEvent> for GpuiMenu {}

impl Focusable for GpuiMenu {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl GpuiMenu {
    /// How long the pointer rests on a submenu's line before the submenu opens.
    pub const SUBMENU_WAIT: Duration = Duration::from_millis(180);

    pub fn new(
        request: MenuRequest,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        cx: &mut Context<Self>,
    ) -> Self {
        let changes = cx.observe(&theme, |_, _, cx| cx.notify());
        Self {
            levels: vec![Level::new(request.entries.into(), request.highlighted, 0)],
            kind: request.kind,
            placement: request.placement,
            theme,
            strings,
            focus: cx.focus_handle(),
            in_bar: false,
            typed: None,
            hover: None,
            _theme_changes: changes,
        }
    }

    /// Make this one of a menu bar's menus.
    pub(crate) fn in_bar(mut self) -> Self {
        self.in_bar = true;
        self
    }

    /// Show new lines in the open menu, as the values it lists change. A submenu stays open
    /// while the new lines have the line that opened it.
    pub fn show(&mut self, entries: Vec<MenuEntry>, cx: &mut Context<Self>) {
        self.hover = None;
        let opened: Vec<SharedString> = self
            .levels
            .windows(2)
            .map(|levels| {
                let line = levels[0].submenu(levels[1].opened_from);
                line.expect("a submenu opens from a submenu's line").id.clone()
            })
            .collect();
        self.levels[0].replace(entries.into());
        for (depth, id) in opened.iter().enumerate() {
            let found =
                self.levels[depth].entries.iter().enumerate().find_map(
                    |(row, entry)| match entry {
                        MenuEntry::Submenu(submenu) if submenu.id == *id => {
                            Some((row, submenu.entries.clone()))
                        }
                        _ => None,
                    },
                );
            let Some((row, entries)) = found else {
                self.levels.truncate(depth + 1);
                break;
            };
            self.levels[depth + 1].opened_from = row;
            self.levels[depth + 1].replace(entries);
        }
        cx.notify();
    }

    /// Opens the submenu of the line `row` with no line of it highlighted, as the pointer
    /// does: the pointer highlights a line when it reaches one.
    fn open_submenu(&mut self, depth: usize, row: usize, cx: &mut Context<Self>) {
        let Some(MenuEntry::Submenu(submenu)) =
            self.levels.get(depth).and_then(|level| level.entries.get(row))
        else {
            return;
        };
        let (entries, opened) = (submenu.entries.clone(), submenu.opened.clone());
        self.levels.truncate(depth + 1);
        self.levels.push(Level::new(entries, None, row));
        if let Some(opened) = opened {
            // The caller shows new lines in this menu, which this call still changes.
            cx.defer(move |cx| opened(cx));
        }
        cx.notify();
    }

    fn submenu_is_open(&self, depth: usize, row: usize) -> bool {
        self.levels.get(depth + 1).is_some_and(|level| level.opened_from == row)
    }

    fn hovered(&mut self, depth: usize, row: usize, inside: bool, cx: &mut Context<Self>) {
        let open = self.submenu_is_open(depth, row);
        let Some(level) = self.levels.get_mut(depth) else {
            return;
        };
        let Some(entry) = level.entries.get(row) else {
            return;
        };
        if !inside {
            if level.highlighted == Some(row) && !open {
                level.highlighted = None;
                self.hover = None;
                cx.notify();
            }
            return;
        }
        if !entry.is_choosable() {
            return;
        }
        let submenu = matches!(entry, MenuEntry::Submenu(_));
        level.highlighted = Some(row);
        self.hover = None;
        if !submenu {
            self.levels.truncate(depth + 1);
        } else if !open {
            self.hover = Some(cx.spawn(async move |menu, cx| {
                cx.background_executor().timer(Self::SUBMENU_WAIT).await;
                // The menu closed while this waited, so it has no submenu to open.
                let _closed = menu.update(cx, |menu, cx| menu.open_submenu(depth, row, cx));
            }));
        }
        cx.notify();
    }

    /// Pick a line, as a click does.
    fn pick(&mut self, depth: usize, row: usize, cx: &mut Context<Self>) {
        self.hover = None;
        match self.levels.get(depth).and_then(|level| level.entries.get(row)) {
            Some(MenuEntry::Item(item)) if item.enabled => {
                cx.emit(MenuEvent::Chosen(item.choose.clone()))
            }
            Some(MenuEntry::Submenu(_)) => self.open_submenu(depth, row, cx),
            _ => {}
        }
    }

    /// Pick a line as Return, Space and a screen reader's press do, which also move into the
    /// submenu that they open. A screen reader's press closes an open submenu instead.
    fn pick_without_pointer(&mut self, depth: usize, row: usize, cx: &mut Context<Self>) {
        self.pick(depth, row, cx);
        if self.submenu_is_open(depth, row) {
            self.highlight_first(depth + 1);
        }
    }

    /// A screen reader's press of a line. `open` is the other state than the one the line drew:
    /// false closes the line's submenu, and true picks the line, as one that opens no submenu
    /// always draws closed.
    fn pick_for_screen_reader(
        &mut self,
        depth: usize,
        row: usize,
        open: bool,
        cx: &mut Context<Self>,
    ) {
        let shown = self.submenu_is_open(depth, row);
        if open && !shown {
            self.pick_without_pointer(depth, row, cx);
        } else if !open && shown {
            self.hover = None;
            self.levels.truncate(depth + 1);
            cx.notify();
        }
    }

    fn highlight_first(&mut self, depth: usize) {
        self.levels[depth].highlight_first();
    }

    fn activate(&mut self, cx: &mut Context<Self>) {
        let depth = self.levels.len() - 1;
        match self.levels[depth].highlighted {
            Some(row) => self.pick_without_pointer(depth, row, cx),
            // The pointer opened this submenu, so the key moves into it.
            None if depth > 0 => {
                self.highlight_first(depth);
                cx.notify();
            }
            None => {}
        }
    }

    fn rtl(&self, cx: &App) -> bool {
        TextDirection::translated(self.strings.read(cx)).is_rtl()
    }

    fn key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        cx.stop_propagation();
        self.hover = None;
        let now = cx.background_executor().now();
        self.typed = self
            .typed
            .take()
            .filter(|typed| now.saturating_duration_since(typed.last_at) <= TYPING_PAUSE);
        let rtl = self.rtl(cx);
        let depth = self.levels.len() - 1;
        let level = &mut self.levels[depth];
        let (deeper, back) = if rtl { ("left", "right") } else { ("right", "left") };
        match event.keystroke.key.as_str() {
            "up" => level.step(false),
            "down" => level.step(true),
            "home" => self.highlight_first(depth),
            "end" => {
                if let Some(row) = level.last_choosable() {
                    level.highlight(row);
                }
            }
            "escape" if depth == 0 => cx.emit(MenuEvent::Dismissed),
            "escape" => {
                self.levels.pop();
            }
            "f10" if self.in_bar => cx.emit(MenuEvent::Dismissed),
            key if key == deeper => match level.highlighted {
                Some(row) if matches!(level.entries[row], MenuEntry::Submenu(_)) => {
                    self.pick_without_pointer(depth, row, cx);
                }
                // The pointer opened this submenu, so the key moves into it.
                None if depth > 0 => self.highlight_first(depth),
                _ if self.in_bar => cx.emit(MenuEvent::Beside(true)),
                _ => {}
            },
            key if key == back => {
                if depth > 0 {
                    self.levels.pop();
                } else if self.in_bar {
                    cx.emit(MenuEvent::Beside(false));
                }
            }
            "space" if self.typed.is_none() => self.activate(cx),
            _ => {
                let modifiers = event.keystroke.modifiers;
                if modifiers.control || modifiers.alt || modifiers.platform {
                    return;
                }
                let Some(characters) = &event.keystroke.key_char else {
                    return;
                };
                let typed =
                    self.typed.get_or_insert_with(|| Typed { words: String::new(), last_at: now });
                typed.words.push_str(&characters.to_lowercase());
                typed.last_at = now;
                if let Some(row) = level.starting_with(&typed.words) {
                    level.highlight(row);
                }
            }
        }
        cx.notify();
    }

    fn face(&self, depth: usize, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.theme.read(cx).theme();
        let level = &self.levels[depth];
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let look = LineLook { theme, kind: self.kind, direction, strings };
        let lines: Vec<MenuLine> = level
            .entries
            .iter()
            .enumerate()
            .map(|(row, entry)| {
                let highlighted = level.highlighted == Some(row);
                let open = self.submenu_is_open(depth, row);
                menu_line(row, entry, highlighted, open, &look, cx)
            })
            .collect();
        let lines: Vec<AnyElement> = lines
            .into_iter()
            .enumerate()
            .map(|(row, line)| match line {
                MenuLine::Text(element) => element,
                MenuLine::Control { view, enabled, submenu, semantics } => {
                    let open = !self.submenu_is_open(depth, row);
                    let reader = cx.listener(move |menu, _: &(), _, cx| {
                        menu.pick_for_screen_reader(depth, row, open, cx)
                    });
                    let view = view.when(enabled, |view| {
                        view.cursor_pointer()
                            .on_hover(cx.listener(move |menu, inside, _, cx| {
                                menu.hovered(depth, row, *inside, cx)
                            }))
                            .on_click(cx.listener(move |menu, _, _, cx| {
                                cx.stop_propagation();
                                menu.pick(depth, row, cx);
                            }))
                            .on_a11y_action(gpui::AccessibleAction::Click, move |_, window, cx| {
                                reader(&(), window, cx)
                            })
                    });
                    MenuLine::finish(view, enabled, submenu, semantics, cx)
                }
            })
            .collect();
        let tallest = window.viewport_size().height - WINDOW_MARGIN * 2. - ThemeSpace::COMPACT * 2.;
        let lines = div()
            .id(("menu-lines", depth))
            .flex()
            .flex_col()
            .max_h(tallest.max(ButtonSize::Regular.height()))
            .overflow_y_scroll()
            .track_scroll(&level.scroll)
            .children(lines);
        menu_face(depth, theme).child(lines).into_any_element()
    }

    fn placed(&self, depth: usize, rtl: bool, face: AnyElement) -> AnyElement {
        let anchored = anchored().snap_to_window_with_margin(WINDOW_MARGIN);
        let anchored = if depth > 0 {
            let level = &self.levels[depth];
            let parent = &self.levels[depth - 1];
            let row = parent.scroll.bounds_for_item(level.opened_from).unwrap_or_default();
            // The submenu's first line is level with its row, and its face
            // covers a few points of the face it opened from.
            let overlap = ThemeSpace::COMPACT - ThemeSpace::INLINE;
            let target = Bounds::new(
                row.origin + parent.scroll.offset() - point(overlap, ThemeSpace::COMPACT),
                size(row.size.width + overlap * 2., row.size.height),
            );
            let (beside, corner) = if rtl {
                (Anchor::TopLeft, Anchor::TopRight)
            } else {
                (Anchor::TopRight, Anchor::TopLeft)
            };
            anchored.attach(target, beside).anchor(corner)
        } else {
            // Right-to-left text swaps which edge leads.
            let left = (Anchor::BottomLeft, Anchor::TopLeft);
            let right = (Anchor::BottomRight, Anchor::TopRight);
            let (leading, trailing) = if rtl { (right, left) } else { (left, right) };
            match self.placement {
                MenuPlacement::Below(button) => anchored
                    .attach(button, leading.0)
                    .anchor(leading.1)
                    .offset(point(px(0.), ThemeSpace::LINE)),
                MenuPlacement::UnderTrailing(button) => anchored
                    .attach(button, trailing.0)
                    .anchor(trailing.1)
                    .offset(point(px(0.), ThemeSpace::INLINE)),
                MenuPlacement::Over { anchor, inset, chosen } => {
                    let entries = &self.levels[0].entries;
                    let chosen = chosen.unwrap_or(0).min(entries.len().saturating_sub(1));
                    let above = entries[..chosen]
                        .iter()
                        .fold(ThemeSpace::COMPACT, |height, entry| height + line_height(entry));
                    let middle = above + ButtonSize::Regular.height() / 2.;
                    let out = words_inset() - inset;
                    let (edge, corner) = if rtl {
                        (anchor.right() + out, Anchor::TopRight)
                    } else {
                        (anchor.left() - out, Anchor::TopLeft)
                    };
                    anchored.anchor(corner).position(point(edge, anchor.center().y - middle))
                }
                // The menu opens from the pointer in the reading direction. The default fit opens
                // it upward where it has no room below.
                MenuPlacement::At(pointer) => {
                    let corner = if rtl { Anchor::TopRight } else { Anchor::TopLeft };
                    gpui::anchored().anchor(corner).position(pointer)
                }
            }
        };
        deferred(anchored.child(face)).with_priority(depth + 1).into_any_element()
    }
}

impl Render for GpuiMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::view_work_counter::ViewWorkCounter::render(window, cx);
        let rtl = self.rtl(cx);
        let faces: Vec<AnyElement> = (0..self.levels.len())
            .map(|depth| {
                let face = self.face(depth, window, cx);
                self.placed(depth, rtl, face)
            })
            .collect();
        div()
            .id("menu")
            .absolute()
            .top_0()
            .left_0()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .on_action(cx.listener(|menu, _: &ConfirmControl, _, cx| {
                cx.stop_propagation();
                menu.activate(cx);
            }))
            .on_action(|_: &FocusNext, _, cx| cx.stop_propagation())
            .on_action(|_: &FocusPrevious, _, cx| cx.stop_propagation())
            .children(faces)
    }
}
