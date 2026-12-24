//! The release's cover beside its identity, a heading that is editable in place: the album's
//! title, its artists and its year.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    text,
    theme::{ThemeRadius, ThemeSpace},
    BridgeArtistField, BridgeCandidateEditField, BridgeRawReleaseEdit, BridgeTrackArtistDisplay,
};
use bae_gpui_bae_kit_services::{ImageCore, PersonSources, ReleaseFormChange};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_form_fields::{EditorOptions, InputKind};
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, InteractiveElement, IntoElement,
    ParentElement, Render, Role, StatefulInteractiveElement, Styled, Window,
};

use crate::{
    album_artist_field::credited, AlbumArtistFieldLook, AlbumArtistFieldWidth,
    AlbumArtistPlaceholder, CreditsEdit, CreditsEditAction, GpuiAlbumArtistField, GpuiInlineField,
    InlineFieldOptions, PeoplePickerServices, ReleaseFieldsSetup, ReleaseMetadataLayout,
};

/// A part of the identity that its host shows.
pub type ReleaseSlot = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// A part of the identity that its host shows while the release has it.
pub type OptionalReleaseSlot = Rc<dyn Fn(&mut Window, &mut App) -> Option<AnyElement>>;

/// What the host puts in the identity.
pub struct ReleaseIdentitySlots {
    /// The cover, in a square of [`ReleaseMetadataLayout::COVER_SIZE`].
    pub cover: ReleaseSlot,
    /// The audio's codec, rate and depth, under the year; `None` where nothing has read the
    /// files.
    pub audio_facts: OptionalReleaseSlot,
    /// The album the release files under, the identity's last row; `None` where the release
    /// files under none or the host shows it elsewhere.
    pub album_row: OptionalReleaseSlot,
}

pub struct GpuiReleaseIdentity<S, H> {
    setup: ReleaseFieldsSetup,
    slots: ReleaseIdentitySlots,
    title: Entity<GpuiInlineField>,
    /// The album artists as core's read found them; `None` while the album names none. A change
    /// to them is made from this when its turn to be sent comes.
    album_people: Entity<Option<BridgeArtistField>>,
    artists: Entity<GpuiAlbumArtistField<S, H>>,
    year: Entity<GpuiInlineField>,
}

impl<S: PersonSources, H: ImageCore> GpuiReleaseIdentity<S, H> {
    pub fn new(
        setup: ReleaseFieldsSetup,
        people: PeoplePickerServices<S, H>,
        slots: ReleaseIdentitySlots,
        values: &BridgeRawReleaseEdit,
        album_people: Option<BridgeArtistField>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let title_name = text!(setup.strings.read(cx), Localizable, "Album title").into_owned();
        let title = album_field(
            &setup,
            AlbumField { field: BridgeCandidateEditField::AlbumTitle, name: title_name },
            values.album_title.clone(),
            window,
            cx,
        );
        let year_name = text!(setup.strings.read(cx), Localizable, "Album year").into_owned();
        let year = album_field(
            &setup,
            AlbumField { field: BridgeCandidateEditField::AlbumYear, name: year_name },
            values.album_year.clone(),
            window,
            cx,
        );
        let shown = shown_artists(album_people.clone());
        let album_people = cx.new(|_| album_people);
        let artists = album_artists(&setup, people, &album_people, shown, cx);
        cx.observe(&setup.theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&setup.strings, |identity, _, cx| identity.rename(cx)).detach();
        Self { setup, slots, title, album_people, artists, year }
    }

    /// Names the title and the year in the window's new language.
    fn rename(&mut self, cx: &mut Context<Self>) {
        let strings = self.setup.strings.read(cx);
        let title = text!(strings, Localizable, "Album title").into_owned();
        let year = text!(strings, Localizable, "Album year").into_owned();
        self.title.update(cx, |field, cx| field.set_words(title.clone(), title, cx));
        self.year.update(cx, |field, cx| field.set_words(year.clone(), year, cx));
        cx.notify();
    }

    /// Turns the title, the artists and the year off while the form takes no change.
    pub fn set_enabled(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.title.update(cx, |field, cx| field.set_enabled(enabled, window, cx));
        self.year.update(cx, |field, cx| field.set_enabled(enabled, window, cx));
        self.artists.update(cx, |field, cx| field.set_enabled(enabled, cx));
    }

    /// Takes the title, the year and the artists of the form.
    pub fn set_values(
        &mut self,
        values: &BridgeRawReleaseEdit,
        album_people: Option<BridgeArtistField>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (title, year) = (values.album_title.clone(), values.album_year.clone());
        self.title.update(cx, |field, cx| field.set_value(title, window, cx));
        self.year.update(cx, |field, cx| field.set_value(year, window, cx));
        if *self.album_people.read(cx) == album_people {
            return;
        }
        let shown = shown_artists(album_people.clone());
        self.artists.update(cx, |field, cx| field.set_shown(shown, cx));
        self.album_people.update(cx, |shown, _| *shown = album_people);
    }
}

fn shown_artists(album_people: Option<BridgeArtistField>) -> BridgeTrackArtistDisplay {
    match album_people {
        Some(field) => BridgeTrackArtistDisplay::Own { field },
        None => BridgeTrackArtistDisplay::Empty,
    }
}

/// One album-level text field of the identity.
struct AlbumField {
    field: BridgeCandidateEditField,
    /// The placeholder, which also names the field to assistive technology.
    name: String,
}

fn album_field<S: PersonSources, H: ImageCore>(
    setup: &ReleaseFieldsSetup,
    AlbumField { field, name }: AlbumField,
    value: String,
    window: &mut Window,
    cx: &mut Context<GpuiReleaseIdentity<S, H>>,
) -> Entity<GpuiInlineField> {
    let is_title = field == BridgeCandidateEditField::AlbumTitle;
    let options = InlineFieldOptions {
        editor: EditorOptions {
            id: if is_title { "album-title".into() } else { "album-year".into() },
            label: name.clone().into(),
            placeholder: name.into(),
            input: InputKind::Text,
        },
        large: is_title,
        quiet: !is_title,
        fits_value: true,
        empty_mark: false,
    };
    let writer = setup.writer.clone();
    let save = move |value, window: &mut Window, cx: &mut App| {
        let change = move |_: &mut App| ReleaseFormChange::Field { field, value };
        writer.send(change, window, cx)
    };
    let theme = setup.theme.clone();
    cx.new(|cx| GpuiInlineField::new(options, value, theme, &setup.commands, save, window, cx))
}

fn album_artists<S: PersonSources, H: ImageCore>(
    setup: &ReleaseFieldsSetup,
    people: PeoplePickerServices<S, H>,
    album_people: &Entity<Option<BridgeArtistField>>,
    shown: BridgeTrackArtistDisplay,
    cx: &mut Context<GpuiReleaseIdentity<S, H>>,
) -> Entity<GpuiAlbumArtistField<S, H>> {
    let (writer, album_people) = (setup.writer.clone(), album_people.clone());
    let on_edit: CreditsEditAction = Rc::new(move |edit: CreditsEdit, window, cx| {
        let album_people = album_people.clone();
        let change = move |cx: &mut App| {
            let mut credits = credited(album_people.read(cx).as_ref());
            edit.apply(&mut credits);
            ReleaseFormChange::AlbumPeople(credits)
        };
        drop(writer.send(change, window, cx));
    });
    let look = AlbumArtistFieldLook {
        placeholder: AlbumArtistPlaceholder::AlbumArtist,
        width: AlbumArtistFieldWidth::Value,
        secondary: true,
    };
    let stack = setup.stack.clone();
    cx.new(|cx| GpuiAlbumArtistField::new(shown, look, people, stack, on_edit, cx))
}

impl<S: PersonSources, H: ImageCore> Render for GpuiReleaseIdentity<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let direction = self.setup.stack.read(cx).direction(cx);
        let cover = (self.slots.cover)(window, cx);
        let audio_facts = (self.slots.audio_facts)(window, cx);
        let album_row =
            (self.slots.album_row)(window, cx).map(|row| div().pt(ThemeSpace::COMPACT).child(row));
        // A cover that is not square stays out of the identity's column.
        let cover = div()
            .flex_none()
            .size(ReleaseMetadataLayout::COVER_SIZE)
            .overflow_hidden()
            .rounded(ThemeRadius::ARTWORK)
            .child(cover);
        let identity = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(self.title.clone())
            .child(direction.row(div()).min_w_0().child(self.artists.clone()))
            .child(self.year.clone())
            .children(audio_facts)
            .children(album_row);
        direction
            .row(div())
            .id("release-identity")
            .role(Role::Group)
            .w_full()
            .items_start()
            .gap(ThemeSpace::GROUP)
            .child(cover)
            .child(identity)
    }
}
