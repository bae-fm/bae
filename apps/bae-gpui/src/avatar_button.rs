//! The title bar's avatar button, which opens the person's menu.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiWindowTheme, ThemeRadius, ThemeSize},
    BridgeCloudHome, BridgeMembersView, BridgePictureTurn, BridgeStorageLocation,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore, SyncStatusStore};
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control, OnReturn},
    shot_elements::{self, Semantics},
    view_work_counter::ViewWorkCounter,
    MenuKind, MenuOpener, MenuPlacement, MenuRequest, Presentations, WindowAction,
};
use bae_gpui_components::{Artwork, Avatar};
use bae_gpui_services::ui_store::{SidePaneTab, UiStore};
use bae_gpui_settings_window::{GpuiLibraryAvatarMenuNoCloudHome, NoCloudHomeReason};
use gpui::{
    div, px, AnyElement, App, Context, ElementId, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Pixels, Render, Role, StatefulInteractiveElement, Styled, Window,
};

use crate::library_avatar_menu::GpuiLibraryAvatarMenu;

/// How wide the picture in the button is.
const PICTURE_SIDE: Pixels = px(22.);

/// Opens the invite to the library stored at the location.
pub type InviteAction = Rc<dyn Fn(BridgeStorageLocation, &mut Window, &mut App)>;

/// What the window does for the lines of the person's menu that open something of its own.
#[derive(Clone)]
pub struct PersonMenuHandlers {
    pub set_up_cloud_home: WindowAction,
    pub add_device: WindowAction,
    pub invite: InviteAction,
    pub settings: WindowAction,
}

/// What the avatar button and its menu read of the open library and its person.
pub struct PersonParts<I: ImageCore> {
    /// The library's people, none until the first read.
    people: Entity<Option<BridgeMembersView>>,
    self_is_admin: Entity<bool>,
    sync_status: SyncStatusStore,
    images: ImageStore<I>,
    handlers: PersonMenuHandlers,
}

impl<I: ImageCore> PersonParts<I> {
    /// `people` is the library's people, none until the first read.
    pub fn new(
        people: Entity<Option<BridgeMembersView>>,
        self_is_admin: Entity<bool>,
        sync_status: SyncStatusStore,
        images: ImageStore<I>,
        handlers: PersonMenuHandlers,
    ) -> Self {
        Self { people, self_is_admin, sync_status, images, handlers }
    }
}

/// The person's picture, or their initials, which opens their menu. A library with no cloud
/// home starts the menu with its setup, and *Add device…* and *Invite someone…* then ask for one
/// first. While a setup that has recorded no storage runs, *Invite someone…* is disabled. The
/// button's place stays empty until core says whether the library has a cloud home, because the
/// menu's first lines come from that.
pub struct GpuiAvatarButton<I: ImageCore> {
    person: PersonParts<I>,
    ui: Entity<UiStore>,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    focus: FocusHandle,
    /// Whether core has said if the library has a cloud home. The button keeps this because a
    /// view that reads the sync status as it draws is drawn again for each change of the status.
    status_read: bool,
}

impl<I: ImageCore> GpuiAvatarButton<I> {
    pub fn new(
        person: PersonParts<I>,
        ui: Entity<UiStore>,
        stack: Entity<Presentations>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&person.people, |_, _, cx| cx.notify()).detach();
        cx.observe(person.sync_status.snapshot(), |button, status, cx| {
            let status_read = status.read(cx).is_some();
            if button.status_read != status_read {
                button.status_read = status_read;
                cx.notify();
            }
        })
        .detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        let status_read = person.sync_status.snapshot().read(cx).is_some();
        Self { person, ui, stack, theme, strings, focus: cx.focus_handle(), status_read }
    }

    fn open(&mut self, opener: &MenuOpener, window: &mut Window, cx: &mut Context<Self>) {
        let status = self.person.sync_status.snapshot().read(cx).as_ref();
        let status = status.expect("the button shows once the status is read");
        let cloud_home = status.cloud_home.clone();
        let entries = self.menu(cloud_home, cx).entries(self.strings.read(cx));
        opener.press(
            |button, _| MenuRequest {
                entries,
                kind: MenuKind::Menu,
                placement: MenuPlacement::UnderTrailing(button),
                highlighted: None,
            },
            window,
            cx,
        );
    }

    fn menu(&self, cloud_home: BridgeCloudHome, cx: &App) -> GpuiLibraryAvatarMenu {
        let handlers = &self.person.handlers;
        let has_cloud_home = cloud_home != BridgeCloudHome::Absent;
        let (on_add_device, on_invite) = match cloud_home {
            BridgeCloudHome::Absent => (
                self.ask_for_cloud_home(NoCloudHomeReason::AddDevice),
                Some(self.ask_for_cloud_home(NoCloudHomeReason::Invite)),
            ),
            BridgeCloudHome::SettingUp => (handlers.add_device.clone(), None),
            BridgeCloudHome::Recorded { location } => {
                (handlers.add_device.clone(), Some(self.invite_to(location)))
            }
            BridgeCloudHome::KeptHere => (
                handlers.add_device.clone(),
                Some(self.invite_to(BridgeStorageLocation::OwnComputer { computer: None })),
            ),
            BridgeCloudHome::KeptOn { computer, route: _ } => {
                let kept_on = BridgeStorageLocation::OwnComputer { computer: Some(computer) };
                (handlers.add_device.clone(), Some(self.invite_to(kept_on)))
            }
        };
        let pane = |tab| -> WindowAction {
            let ui = self.ui.clone();
            Rc::new(move |_, cx| ui.update(cx, |ui, cx| ui.open_side_pane(tab, cx)))
        };
        GpuiLibraryAvatarMenu {
            has_cloud_home,
            is_admin: *self.person.self_is_admin.read(cx),
            on_set_up_cloud_home: handlers.set_up_cloud_home.clone(),
            on_add_device,
            on_invite,
            on_playlists: pane(SidePaneTab::Playlists),
            on_history: pane(SidePaneTab::History),
            on_settings: handlers.settings.clone(),
        }
    }

    /// Opens the invite sheet for a library stored at `location`.
    fn invite_to(&self, location: BridgeStorageLocation) -> WindowAction {
        let invite = self.person.handlers.invite.clone();
        Rc::new(move |window, cx| invite(location.clone(), window, cx))
    }

    /// Opens the sheet that says `reason` needs sync first.
    fn ask_for_cloud_home(&self, reason: NoCloudHomeReason) -> WindowAction {
        let set_up = self.person.handlers.set_up_cloud_home.clone();
        let (stack, theme, strings) =
            (self.stack.clone(), self.theme.clone(), self.strings.clone());
        Rc::new(move |window, cx| {
            GpuiLibraryAvatarMenuNoCloudHome::open(
                reason,
                set_up.clone(),
                &stack,
                theme.clone(),
                strings.clone(),
                window,
                cx,
            )
        })
    }

    /// How the button draws its picture.
    pub fn artwork(theme: GpuiTheme) -> Artwork {
        Avatar::artwork(PICTURE_SIDE, theme)
    }

    /// The person's picture, or a plain tile while they have no profile.
    fn picture(&self, theme: GpuiTheme, window: &mut Window, cx: &mut App) -> AnyElement {
        let people = self.person.people.read(cx).as_ref();
        let own = people.and_then(|people| people.own.as_ref());
        match own.and_then(|own| own.profile.clone()) {
            Some(profile) => Avatar::load(
                "avatar-button-picture".into(),
                &profile.id,
                &profile.initials,
                profile.avatar_version.as_deref(),
                PICTURE_SIDE,
                theme,
                BridgePictureTurn::Visible,
                &self.person.images,
                window,
                cx,
            ),
            None => Avatar::initials("".into(), Self::artwork(theme)),
        }
    }
}

impl<I: ImageCore> Render for GpuiAvatarButton<I> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let place = div().flex_none().size(ThemeSize::HIT_TARGET);
        if !self.status_read {
            return place.into_any_element();
        }
        let theme = self.theme.read(cx).theme();
        let label = text!(self.strings.read(cx), Localizable, "Your menu").into_owned();
        let control = Control::new("avatar-button", label.clone(), &self.focus);
        let opener = MenuOpener::of(&ElementId::from("avatar-button"), &self.stack, window, cx);
        let face = div()
            .size(ThemeSize::HIT_TARGET)
            .flex()
            .items_center()
            .justify_center()
            .rounded(ThemeRadius::CONTROL)
            .child(self.picture(theme, window, cx));
        let view = control
            .element(face, Role::Button, theme)
            .hover(|style| style.bg(theme.color(GpuiThemeColor::HOVER)))
            .active(|style| style.bg(theme.color(GpuiThemeColor::PRESSED)))
            .aria_expanded(opener.is_open())
            .tooltip(help_tip(control.label.clone(), theme));
        let mut semantics = Semantics::new(shot_elements::Role::Popup, "Button");
        semantics.label = Some(label);
        let record = opener.anchor().record();
        let button = cx.weak_entity();
        let press = control.action(view, OnReturn::PassOn, move |window, cx| {
            // A released button opens no menu.
            button.update_unless_released(cx, |button, cx| button.open(&opener, window, cx));
        });
        place
            .relative()
            .child(press.menu(true).observed(semantics, cx))
            .child(record)
            .into_any_element()
    }
}
