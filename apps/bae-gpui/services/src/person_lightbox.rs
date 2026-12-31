use std::sync::Arc;

use bae_gpui_bae_kit::{
    bridge_words::{SourceNamed, SourceNames},
    strings::Strings,
    text, BridgeCoverImageSource, BridgeError, BridgeFetchedSource, BridgePersonGallery,
    BridgePersonGalleryGroup, BridgePersonGalleryImage, BridgePersonGalleryPicture,
};
use bae_gpui_bae_kit_services::{AsyncSubscriptionReader, ImageContent, PersonSources};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{Context, EventEmitter};

use crate::lightbox_place::{
    LightboxDiscogsLine, LightboxGroup, LightboxItem, LightboxNeighbors, LightboxPlace,
};

/// The read of the pictures failed, with why.
pub struct ReadFailed(pub BridgeError);

impl EventEmitter<ReadFailed> for PersonLightbox {}

/// What the lightbox over a person's page shows.
pub enum PersonLightboxContent {
    /// No picture yet, and core is still asking.
    Waiting,
    Pictures(LightboxPlace<LightboxItem>),
    /// No picture to show, and what the lightbox says in its place.
    Message {
        title: String,
        detail: Option<String>,
    },
}

/// The lightbox over a person's page: core's read of the pictures it shows, and the one of them
/// the person looks at. The read asks the sources while the lightbox is open, and dropping it
/// ends the read.
pub struct PersonLightbox {
    /// The person's name, for the words of a lightbox with no picture.
    name: String,
    gallery: AsyncSubscriptionReader<BridgePersonGallery>,
    /// The id of the picture the person looks at; none until there is one. A picture that
    /// arrives later doesn't replace it.
    chosen: Option<String>,
}

impl PersonLightbox {
    /// Follow the pictures of the person `person_id`, whose name is `name`.
    pub fn new<S: PersonSources>(
        person_id: String,
        name: String,
        people: &Arc<S>,
        unanswered: &UnansweredCount,
        on_cancel_error: impl Fn(BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_self(|lightbox, _| lightbox.keep_chosen()).detach();
        let mut gallery = AsyncSubscriptionReader::default();
        gallery.open(
            people.clone().person_gallery(person_id),
            unanswered,
            cx,
            |lightbox: &mut Self| &mut lightbox.gallery,
            |_, error, cx| cx.emit(ReadFailed(error)),
            on_cancel_error,
        );
        Self { name, gallery, chosen: None }
    }

    /// Show the picture `id` names.
    pub fn show(&mut self, id: String, cx: &mut Context<Self>) {
        self.chosen = Some(id);
        cx.notify();
    }

    /// Keep the picture the person looks at while core still lists it, and open on the one core
    /// names otherwise.
    fn keep_chosen(&mut self) {
        self.chosen = match self.gallery.value() {
            Some(BridgePersonGallery::Pictures { groups, opens_on, .. }) => {
                let mut listed = groups.iter().flat_map(|group| group.pictures());
                let kept = self.chosen.take().filter(|id| listed.any(|other| other.id == *id));
                kept.or_else(|| Some(opens_on.id.clone()))
            }
            _ => None,
        };
    }

    pub fn content(&self, strings: &Strings) -> PersonLightboxContent {
        let message = |title, detail| PersonLightboxContent::Message { title, detail };
        match self.gallery.value() {
            None | Some(BridgePersonGallery::Waiting) => PersonLightboxContent::Waiting,
            Some(BridgePersonGallery::Pictures {
                groups,
                opens_on,
                shows_strip,
                keeps_discogs_line,
            }) => {
                let shown = groups
                    .iter()
                    .flat_map(|group| group.pictures())
                    .find(|picture| self.chosen.as_ref() == Some(&picture.id))
                    .unwrap_or(opens_on);
                PersonLightboxContent::Pictures(LightboxPlace {
                    groups: groups
                        .iter()
                        .map(|group| LightboxGroup {
                            title: title(group, strings),
                            items: group.pictures().iter().map(|one| item(one, strings)).collect(),
                            waiting: matches!(group, BridgePersonGalleryGroup::Waiting { .. }),
                        })
                        .collect(),
                    current: item(shown, strings),
                    neighbors: shown.neighbours.clone().map(|around| LightboxNeighbors {
                        previous: around.previous,
                        next: around.next,
                    }),
                    shows_strip: *shows_strip,
                    discogs_line: keeps_discogs_line
                        .then(|| LightboxDiscogsLine { page: shown.discogs_page.clone() }),
                })
            }
            Some(BridgePersonGallery::Unreachable { sources }) => {
                let sources = sources.named(strings);
                let line = text!(strings, Core, "ui.person.lightbox.unreachable", sources);
                message(line.into_owned(), None)
            }
            Some(BridgePersonGallery::DiscogsNeedsKey) => message(
                BridgeFetchedSource::Discogs.name(strings).into_owned(),
                Some(text!(strings, Core, "ui.person.lightbox.needs_key").into_owned()),
            ),
            Some(BridgePersonGallery::NoPictures) => {
                let line = text!(strings, Core, "ui.person.lightbox.none", self.name);
                message(line.into_owned(), None)
            }
        }
    }
}

fn title(group: &BridgePersonGalleryGroup, strings: &Strings) -> String {
    match group {
        BridgePersonGalleryGroup::Library { .. } => {
            text!(strings, Core, "ui.person.lightbox.kept").into_owned()
        }
        BridgePersonGalleryGroup::Source { source, .. }
        | BridgePersonGalleryGroup::Waiting { source } => source.name(strings).into_owned(),
    }
}

/// A picture under the words that say where it is from.
fn item(picture: &BridgePersonGalleryPicture, strings: &Strings) -> LightboxItem {
    let (label, image) = match &picture.image {
        BridgePersonGalleryImage::Kept { image } => (
            text!(strings, Core, "ui.person.lightbox.kept.caption"),
            BridgeCoverImageSource::Library { image: image.clone() }.into(),
        ),
        BridgePersonGalleryImage::Source { source, url } => {
            let source = source.name(strings);
            (
                text!(strings, Core, "ui.person.lightbox.source.caption", source),
                ImageContent::SourcePicture { url: url.clone() },
            )
        }
    };
    LightboxItem { id: picture.id.clone(), label: label.into_owned(), image }
}
