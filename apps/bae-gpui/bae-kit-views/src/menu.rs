//! The lines of a menu, as the views that open one list them.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text, BridgeStars};
use gpui::{AnyView, App, Pixels, SharedString, Window};

use crate::WindowAction;

/// Builds a menu's lines as it opens, so they name what its control stands
/// for then.
pub type MenuLines = Rc<dyn Fn(&mut App) -> Vec<MenuEntry>>;

/// Picks one of a pop-up's values.
pub type PopUpChoose<V> = Rc<dyn Fn(&V, &mut Window, &mut App)>;

/// One line of a menu.
#[derive(Clone)]
pub enum MenuEntry {
    Item(GpuiMenuItem),
    Divider,
    /// A quiet title over the group of items under it.
    Heading(SharedString),
    /// A sentence that wraps and chooses nothing.
    Note(SharedString),
    /// The line of a menu whose items are still being read.
    Waiting,
    Submenu(MenuSubmenu),
}

/// A line that does something when picked.
#[derive(Clone)]
pub struct GpuiMenuItem {
    /// Which choice the line stands for among its menu's lines, the same while its title and
    /// place change: its title, unless the title changes while the menu is open.
    pub id: SharedString,
    pub title: SharedString,
    pub checked: bool,
    pub enabled: bool,
    /// The rating whose stars the line shows in place of its title, which a
    /// screen reader still reads.
    pub stars: Option<BridgeStars>,
    /// The second line of a two-line item.
    pub detail: Option<MenuDetail>,
    /// The keys that do the same as picking the line, shown at its end.
    pub shortcut: Option<SharedString>,
    /// Whether the line opens a web page, which shows its title as a link's words, in detail
    /// type and the secondary colour.
    pub link: bool,
    pub choose: WindowAction,
}

impl GpuiMenuItem {
    pub fn new(
        title: impl Into<SharedString>,
        choose: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        let title = title.into();
        Self {
            id: title.clone(),
            title,
            checked: false,
            enabled: true,
            stars: None,
            detail: None,
            shortcut: None,
            link: false,
            choose: Rc::new(choose),
        }
    }

    /// A line that opens a web page, which `open` does.
    pub fn link(
        words: impl Into<SharedString>,
        open: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self { link: true, ..Self::new(words, open) }
    }

    /// Say which choice a line stands for whose title changes while its menu is open.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn stars(mut self, stars: BridgeStars) -> Self {
        self.stars = Some(stars);
        self
    }

    pub fn shortcut(mut self, shortcut: Option<SharedString>) -> Self {
        self.shortcut = shortcut;
        self
    }
}

#[derive(Clone, PartialEq, Eq)]
pub enum MenuDetail {
    Text(SharedString),
    /// A value that is still being read.
    Reading,
}

/// A line that opens more lines beside it.
#[derive(Clone)]
pub struct MenuSubmenu {
    /// Which thing the line stands for, the same while its title, place and lines change.
    pub id: SharedString,
    pub title: SharedString,
    pub entries: Rc<[MenuEntry]>,
    pub accessory: Option<MenuAccessory>,
    /// Told each time the submenu opens, for a caller that reads its lines then and shows them
    /// in the open menu.
    pub opened: Option<SubmenuOpened>,
}

/// What a caller does when one of its submenus opens.
pub type SubmenuOpened = Rc<dyn Fn(&mut App)>;

/// The two drawings of a line's mark of work in progress, such as a ring filled as far as the
/// work has got: `highlighted` draws in the colour of the words on a highlighted line.
#[derive(Clone)]
pub struct MenuProgressMark {
    pub resting: AnyView,
    pub highlighted: AnyView,
    /// The side of the square each drawing takes.
    pub side: Pixels,
}

/// The state a submenu's line shows before its chevron, with the words the
/// line shows under a resting pointer.
#[derive(Clone)]
pub enum MenuAccessory {
    Problem(Option<SharedString>),
    /// A mark of a scan in progress. A screen reader reads `words`, which name the work, and
    /// then `help`.
    Scanning {
        words: SharedString,
        help: Option<SharedString>,
        mark: MenuProgressMark,
    },
    Network(Option<SharedString>),
}

impl MenuEntry {
    /// The line that says a menu's other lines are still being read.
    #[must_use]
    pub fn reading(strings: &Strings) -> Self {
        let words = text!(strings, Localizable, "Reading…").into_owned();
        Self::Item(GpuiMenuItem::new(words, |_, _| {}).enabled(false))
    }

    /// Which thing a line that can be chosen stands for.
    pub(crate) fn id(&self) -> Option<&SharedString> {
        match self {
            Self::Item(item) => Some(&item.id),
            Self::Submenu(submenu) => Some(&submenu.id),
            Self::Divider | Self::Heading(_) | Self::Note(_) | Self::Waiting => None,
        }
    }

    pub fn title(&self) -> Option<&SharedString> {
        match self {
            Self::Item(item) => Some(&item.title),
            Self::Submenu(submenu) => Some(&submenu.title),
            Self::Divider | Self::Heading(_) | Self::Note(_) | Self::Waiting => None,
        }
    }

    /// Whether the highlight can rest on this line.
    pub fn is_choosable(&self) -> bool {
        match self {
            Self::Item(item) => item.enabled,
            Self::Submenu(_) => true,
            Self::Divider | Self::Heading(_) | Self::Note(_) | Self::Waiting => false,
        }
    }
}

/// One choice of a pop-up, or a line between its choices.
pub enum PopUpEntry<V> {
    Option(PopUpOption<V>),
    Divider,
    Note(SharedString),
    Waiting,
}

pub struct PopUpOption<V> {
    pub title: SharedString,
    pub value: V,
    pub detail: Option<MenuDetail>,
}

/// A pop-up's choices as menu lines, the chosen one checked. A choice whose
/// value is still being read is not checked and cannot be picked.
pub fn pop_up_entries<V: Clone + PartialEq + 'static>(
    choices: Vec<PopUpEntry<V>>,
    selection: &V,
    choose: PopUpChoose<V>,
) -> Vec<MenuEntry> {
    choices
        .into_iter()
        .map(|choice| match choice {
            PopUpEntry::Option(option) => {
                let reading = option.detail == Some(MenuDetail::Reading);
                let checked = !reading && option.value == *selection;
                let choose = choose.clone();
                let value = option.value;
                MenuEntry::Item(GpuiMenuItem {
                    id: option.title.clone(),
                    title: option.title,
                    checked,
                    enabled: !reading,
                    stars: None,
                    detail: option.detail,
                    shortcut: None,
                    link: false,
                    choose: Rc::new(move |window, cx| choose(&value, window, cx)),
                })
            }
            PopUpEntry::Divider => MenuEntry::Divider,
            PopUpEntry::Note(words) => MenuEntry::Note(words),
            PopUpEntry::Waiting => MenuEntry::Waiting,
        })
        .collect()
}
