use bae_gpui_bae_kit::{
    BridgeAlbumLayout, BridgeError, BridgeListedSection, BridgePersonHead, BridgePersonListing,
    BridgePersonShownText,
};
use bae_gpui_bae_kit_services::{DetailReader, PersonReads};
use bae_gpui_bae_kit_store::{Delivery, PulledValues, ScreenSubscription};
use gpui::{App, AppContext, Context, Entity, WindowId};

use crate::LibraryPageServices;

/// A live read of one person's head, shared by the page and the editor it opens. The read stops
/// when both release it.
pub struct PersonHeadReader {
    value: Option<BridgePersonHead>,
    read: DetailReader<BridgePersonHead>,
}

impl PersonHeadReader {
    /// The head, none before it arrives and after the library stops holding the person.
    pub fn value(&self) -> Option<&BridgePersonHead> {
        self.value.as_ref()
    }

    pub(crate) fn open<S: PersonReads, H: 'static>(
        services: &LibraryPageServices<S, H>,
        person_id: String,
        window: WindowId,
        cx: &mut App,
    ) -> Entity<Self> {
        cx.new(|cx: &mut Context<Self>| {
            let mut head = Self { value: None, read: DetailReader::default() };
            let failures = services.pictures.clone();
            let opened = head.read.show_with_context(
                person_id,
                |id| services.pictures.people().person_head(id.clone()),
                services.pictures.unanswered(),
                cx,
                move |head: &mut Self, _, answer, cx| match answer {
                    Ok(value) => {
                        head.value = value;
                        Delivery::Changed
                    }
                    Err(error) => {
                        failures.show_error(window, &error, cx);
                        Delivery::Unchanged
                    }
                },
                services.pictures.cancel_failed(),
            );
            if let Err(error) = opened {
                services.pictures.show_error(window, &error, cx);
            }
            head
        })
    }
}

/// The live reads one person's page draws beside its head, open for one artist: the bio and
/// links it shows for the device's language, and the sections it has for the tiles a row holds,
/// with whether the catalogs' lists are saved whole. Each value shows as its query delivers it.
pub(crate) struct PersonPageReader {
    /// The device's language, which the bio and links are read for.
    language: String,
    shown_text: Option<BridgePersonShownText>,
    listing: Option<BridgePersonListing>,
    shown_read: ScreenSubscription,
    sections_read: ScreenSubscription,
}

impl PersonPageReader {
    pub(crate) fn open<S: PersonReads, H: 'static>(
        services: &LibraryPageServices<S, H>,
        person_id: &str,
        window: WindowId,
        cx: &mut App,
    ) -> Entity<Self> {
        cx.new(|cx: &mut Context<Self>| {
            let mut reader = Self {
                language: device_language(services, cx),
                shown_text: None,
                listing: None,
                shown_read: ScreenSubscription::default(),
                sections_read: ScreenSubscription::default(),
            };
            reader.read_shown_text(services, person_id, window, cx);
            reader
        })
    }

    pub(crate) fn shown_text(&self) -> Option<&BridgePersonShownText> {
        self.shown_text.as_ref()
    }

    /// The sections the person has, none before they arrive.
    pub(crate) fn sections(&self) -> Option<&[BridgeListedSection]> {
        self.listing.as_ref().map(|listing| listing.sections.as_slice())
    }

    /// The sections with the state of each list the catalogs answer, none before they arrive.
    pub(crate) fn listing(&self) -> Option<&BridgePersonListing> {
        self.listing.as_ref()
    }

    /// Read the bio and links again when the device's language is no longer the one they were
    /// read for. The ones shown stay until the new ones arrive.
    pub(crate) fn follow_language<S: PersonReads, H: 'static>(
        &mut self,
        services: &LibraryPageServices<S, H>,
        person_id: &str,
        window: WindowId,
        cx: &mut Context<Self>,
    ) {
        let language = device_language(services, cx);
        if language != self.language {
            self.language = language;
            self.read_shown_text(services, person_id, window, cx);
        }
    }

    fn read_shown_text<S: PersonReads, H: 'static>(
        &mut self,
        services: &LibraryPageServices<S, H>,
        person_id: &str,
        window: WindowId,
        cx: &mut Context<Self>,
    ) {
        let language = self.language.clone();
        match services.pictures.people().person_shown_text(person_id.to_owned(), language) {
            Ok(values) => {
                read(&mut self.shown_read, values, services, window, cx, |reader, value| {
                    reader.shown_text = Some(value)
                })
            }
            Err(error) => services.pictures.show_error(window, &error, cx),
        }
    }

    /// Read the sections the page of `person_id` has, for a page that fits `tiles_per_row`
    /// tiles in a row, ending the sections read before.
    pub(crate) fn open_sections<S: PersonReads, H: 'static>(
        &mut self,
        services: &LibraryPageServices<S, H>,
        person_id: &str,
        tiles_per_row: u64,
        window: WindowId,
        cx: &mut Context<Self>,
    ) {
        let layout = BridgeAlbumLayout::Tiles { per_row: tiles_per_row };
        match services.pictures.people().person_listing(person_id.to_owned(), layout) {
            Ok(values) => {
                read(&mut self.sections_read, values, services, window, cx, |reader, value| {
                    reader.listing = Some(value)
                })
            }
            Err(error) => services.pictures.show_error(window, &error, cx),
        }
    }
}

fn device_language<S, H>(services: &LibraryPageServices<S, H>, cx: &App) -> String {
    services.pictures.strings().read(cx).locales().device_language.id.to_string()
}

/// Follow `values` into the page: each answer goes to `apply`, and a failure shows.
fn read<V: 'static, S: PersonReads, H: 'static>(
    subscription: &mut ScreenSubscription,
    values: std::sync::Arc<PulledValues<V>>,
    services: &LibraryPageServices<S, H>,
    window: WindowId,
    cx: &Context<PersonPageReader>,
    apply: impl Fn(&mut PersonPageReader, V) + 'static,
) {
    let failures = services.pictures.clone();
    subscription.start_with_context(
        values,
        services.pictures.unanswered(),
        cx,
        move |reader, answer: Result<V, BridgeError>, cx| match answer {
            Ok(value) => {
                apply(reader, value);
                Delivery::Changed
            }
            Err(error) => {
                failures.show_error(window, &error, cx);
                Delivery::Unchanged
            }
        },
        |_| {},
        services.pictures.cancel_failed(),
    );
}
