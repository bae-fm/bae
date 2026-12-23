use bae_gpui_bae_kit::{BridgeError, BridgePersonHead, BridgePersonSection, BridgePersonShownText};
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
            let failures = services.clone();
            let opened = head.read.show_with_context(
                person_id,
                |id| services.people.person_head(id.clone()),
                &services.unanswered,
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
                services.cancel_failed(),
            );
            if let Err(error) = opened {
                services.show_error(window, &error, cx);
            }
            head
        })
    }
}

/// The live reads one person's page draws beside its head, open for one artist: the bio and
/// links it shows for the device's language, and the sections it has for the tiles a row holds.
/// Each value shows as its query delivers it.
pub(crate) struct PersonPageReader {
    shown_text: Option<BridgePersonShownText>,
    sections: Option<Vec<BridgePersonSection>>,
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
                shown_text: None,
                sections: None,
                shown_read: ScreenSubscription::default(),
                sections_read: ScreenSubscription::default(),
            };
            let language = services.strings.read(cx).locales().device_language.id.to_string();
            match services.people.person_shown_text(person_id.to_owned(), language) {
                Ok(values) => {
                    read(&mut reader.shown_read, values, services, window, cx, |reader, value| {
                        reader.shown_text = Some(value)
                    })
                }
                Err(error) => services.show_error(window, &error, cx),
            }
            reader
        })
    }

    pub(crate) fn shown_text(&self) -> Option<&BridgePersonShownText> {
        self.shown_text.as_ref()
    }

    pub(crate) fn sections(&self) -> &[BridgePersonSection] {
        self.sections.as_deref().unwrap_or_default()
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
        match services.people.person_sections(person_id.to_owned(), tiles_per_row) {
            Ok(values) => {
                read(&mut self.sections_read, values, services, window, cx, |reader, value| {
                    reader.sections = Some(value.sections)
                })
            }
            Err(error) => services.show_error(window, &error, cx),
        }
    }

    /// Stop the text and sections reads.
    pub(crate) fn close(&mut self) {
        drop(self.shown_read.stop());
        drop(self.sections_read.stop());
    }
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
    let failures = services.clone();
    subscription.start_with_context(
        values,
        &services.unanswered,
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
        services.cancel_failed(),
    );
}
