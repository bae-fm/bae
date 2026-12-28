//! What a person's editor, its Link sheet and its pictures sheet read, which the shots of their
//! boards and the editor's tests both stage.

use bae_gpui_bae_kit::{
    BridgeAskingSources, BridgeCatalogArtistMatch, BridgeCatalogSays, BridgeCatalogSearchState,
    BridgeEditLanguage, BridgeFetchedSource, BridgeImageRef, BridgeLibraryImageType,
    BridgeLookupCatalog, BridgePersonBio, BridgePersonEditText, BridgePersonEditTextRequest,
    BridgePersonHead, BridgePersonPicture, BridgePersonPictures, BridgePersonSource,
    BridgePersonSourcePictures, BridgePictureSection, BridgePictureSectionState,
    BridgeSourcePicture,
};
use bae_gpui_fake_core::{FakePeopleFixtures, FakePersonEditor};

use crate::board_portrait::board_portrait;

/// The tag of the second language of [`edit_text`]'s library, after English.
const SWEDISH: &str = "sv";

/// The request for the editor's text of `person_id` in `language`, the library's first for none.
pub fn text_request(person_id: &str, language: Option<&str>) -> BridgePersonEditTextRequest {
    BridgePersonEditTextRequest { person_id: person_id.into(), language: language.map(Into::into) }
}

/// The editor's text in `language` of a library with English and Svenska, whose name comes from
/// Discogs and whose bio `bio` from Wikipedia, with no links.
pub fn edit_text(language: &str, bio: &str) -> BridgePersonEditText {
    let edit_language = |tag: &str, name: &str| BridgeEditLanguage {
        tag: tag.into(),
        name: name.into(),
        selected: tag == language,
    };
    BridgePersonEditText {
        name_source: Some(BridgePersonSource::Discogs),
        links_source: None,
        language: language.into(),
        bio: Some(BridgePersonBio { text: bio.into(), source: BridgePersonSource::Wikipedia }),
        links: Vec::new(),
        languages: Some(vec![edit_language("en", "English"), edit_language(SWEDISH, "Svenska")]),
        discogs_page: None,
    }
}

/// The kept picture `picture_id`, which has no image and was copied from no source.
pub fn kept_picture(picture_id: &str, is_main: bool) -> BridgePersonPicture {
    BridgePersonPicture {
        picture_id: picture_id.into(),
        image: None,
        is_main,
        origin_url: None,
        discogs_page: None,
    }
}

/// The list of the kept pictures `pictures`.
pub fn kept_list(pictures: Vec<BridgePersonPicture>) -> BridgePersonPictures {
    let count = u32::try_from(pictures.len()).expect("a few pictures");
    BridgePersonPictures { pictures, count }
}

/// One artist that MusicBrainz lists as `name`, which it tells apart by `disambiguation`.
pub fn catalog_artist(
    record_id: &str,
    name: &str,
    disambiguation: &str,
) -> BridgeCatalogArtistMatch {
    BridgeCatalogArtistMatch {
        record_id: record_id.into(),
        name: name.into(),
        says: BridgeCatalogSays::MusicBrainz {
            disambiguation: Some(disambiguation.into()),
            kind: None,
            country: None,
            begin: None,
            end: None,
        },
    }
}

/// MusicBrainz's answer to a search, of whose `matches` the first is selected.
pub fn found_artists(matches: Vec<BridgeCatalogArtistMatch>) -> BridgeCatalogSearchState {
    let selected_record_id = matches.first().map(|first| first.record_id.clone());
    BridgeCatalogSearchState::Found { matches, selected_record_id, discogs_page: None }
}

/// What a person's editor reads as it opens, and its Link sheet as that opens.
pub struct EditorReads {
    pub head: BridgePersonHead,
    pub pictures: BridgePersonPictures,
    /// The text in the library's first language.
    pub english: BridgePersonEditText,
    pub swedish: BridgePersonEditText,
    /// MusicBrainz's answer to the Link sheet's search for the person's name.
    pub search: BridgeCatalogSearchState,
}

impl EditorReads {
    /// Has `fixtures` answer the editor's reads of the person of [`Self::head`].
    pub fn set(self, fixtures: &mut FakePeopleFixtures) {
        let Self { head, pictures, english, swedish, search } = self;
        let id = head.person_id.clone();
        let searched = (BridgeLookupCatalog::MusicBrainz, head.name.clone());
        fixtures.head.set(id.clone(), vec![Ok(Some(head))]);
        fixtures.editor.pictures.set(id.clone(), vec![Ok(pictures)]);
        fixtures.editor.text.set(text_request(&id, None), vec![Ok(Some(english))]);
        fixtures.editor.text.set(text_request(&id, Some(SWEDISH)), vec![Ok(Some(swedish))]);
        fixtures.editor.catalog_search.set(searched, vec![Ok(search)]);
    }
}

/// The source sections of [`PicturesSample`], with how many pictures each has.
const SOURCES: [(BridgeFetchedSource, usize); 2] =
    [(BridgeFetchedSource::Commons, 3), (BridgeFetchedSource::Discogs, 4)];

/// What the sources have answered in one state of the pictures sheet.
#[derive(Clone, Copy, PartialEq)]
pub enum Remote {
    Answered,
    Fetching,
    Busy,
    Offline,
}

/// One state of the pictures a person keeps and the sources give.
#[derive(Clone, Copy)]
pub struct PicturesSample {
    pub kept: usize,
    /// The place (from 1) of the kept picture that is the main one.
    pub main: usize,
    pub remote: Remote,
    /// The source picture the library keeps a copy of, as the places (from 1) of its section and
    /// of the picture in it.
    pub copied: Option<(usize, usize)>,
    /// The place (from 1) of the kept picture that bae copied from Discogs.
    pub discogs_copy: Option<usize>,
}

/// Two kept pictures, and what every source answered.
pub const SAMPLE: PicturesSample =
    PicturesSample { kept: 2, main: 1, remote: Remote::Answered, copied: None, discogs_copy: None };

/// The address of the page each Discogs data notice of the sample opens.
pub const DISCOGS_NOTICE_PAGE: &str = "https://example.invalid/discogs";

/// The library address of the source picture at `place` of section `section`, both from 1.
fn source_url(section: usize, place: usize) -> String {
    format!("https://example.invalid/{section}/{place}")
}

impl PicturesSample {
    /// The kept picture at `place` (from 1) as [`Self::set`] names it.
    pub fn kept_id(place: usize) -> String {
        format!("kept-{place}")
    }

    /// The source and address of the source picture at `place` of section `section`, both from 1.
    pub fn source(section: usize, place: usize) -> (BridgeFetchedSource, String) {
        (SOURCES[section - 1].0, source_url(section, place))
    }

    /// The kept pictures of this state, whose images and reads [`Self::set`] answers.
    pub fn kept_pictures(&self) -> BridgePersonPictures {
        let picture = |place| {
            let picture_id = Self::kept_id(place);
            let mut picture = kept_picture(&picture_id, place == self.main);
            picture.image = Some(BridgeImageRef {
                id: picture_id,
                version: "1".into(),
                image_type: BridgeLibraryImageType::PersonPicture,
            });
            picture.discogs_page = (self.discogs_copy == Some(place))
                .then(|| DISCOGS_NOTICE_PAGE.parse().expect("a valid address"));
            picture
        };
        kept_list((1..=self.kept).map(picture).collect())
    }

    /// Has `editor` answer the reads of the pictures of `person_id`, whose pictures are those of
    /// `name` on the boards. Returns the kept pictures, and each one's image with its bytes,
    /// which the caller has its images answer.
    pub fn set(
        &self,
        person_id: &str,
        name: &str,
        editor: &mut FakePersonEditor,
    ) -> (BridgePersonPictures, Vec<(BridgeImageRef, Vec<u8>)>) {
        let mut images = Vec::new();
        let kept = self.kept_pictures();
        for (place, picture) in (1..).zip(&kept.pictures) {
            let image = picture.image.clone().expect("a sample's kept picture has an image");
            images.push((image, board_portrait(name, 0, place)));
            let answer = vec![Ok(Some(picture.clone()))];
            editor.picture.set((person_id.into(), picture.picture_id.clone()), answer);
        }
        editor.pictures.set(person_id.into(), vec![Ok(kept.clone())]);

        let mut sections = Vec::new();
        for (index, (source, count)) in SOURCES.into_iter().enumerate() {
            let section = index + 1;
            let mut pictures = Vec::new();
            for place in 1..=count {
                let url = source_url(section, place);
                let copied = self.copied == Some((section, place));
                let bytes = board_portrait(name, section, place);
                editor.picture_bytes.set(url.clone(), vec![Ok(bytes)]);
                editor.kept.set((person_id.into(), url.clone()), vec![Ok(copied)]);
                pictures.push(BridgeSourcePicture { url, kept: copied });
            }
            let state = BridgePictureSectionState::Pictures {
                pictures,
                count: count as u32,
                discogs_page: (source == BridgeFetchedSource::Discogs)
                    .then(|| DISCOGS_NOTICE_PAGE.parse().expect("a valid address")),
            };
            sections.push(BridgePictureSection { source, state });
        }
        let asked: Vec<_> = SOURCES.iter().map(|(source, _)| *source).collect();
        let answered = self.remote == Remote::Answered;
        let sources = BridgePersonSourcePictures {
            sections: if answered { sections } else { Vec::new() },
            asking: match self.remote {
                Remote::Fetching => Some(BridgeAskingSources::Named { sources: asked.clone() }),
                Remote::Busy => Some(BridgeAskingSources::MusicBrainzBusy),
                Remote::Answered | Remote::Offline => None,
            },
            unreachable: (self.remote == Remote::Offline).then_some(asked),
        };
        editor.source_pictures.set(person_id.into(), vec![Ok(sources)]);
        (kept, images)
    }
}
