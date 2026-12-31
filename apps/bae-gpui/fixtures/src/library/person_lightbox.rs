//! The library whose person has the pictures that the boards of a person's lightbox show.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeFetchedSource, BridgeImageRef, BridgeLibraryImageType, BridgePersonGallery,
    BridgePersonGalleryGroup, BridgePersonGalleryImage, BridgePersonGalleryNeighbours,
    BridgePersonGalleryPicture,
};
use bae_gpui_fake_core::FakeLibrary;

use super::people::{self, Person, DISCOGS_PAGE};
use crate::{board_portrait::board_portrait, main_window::answer_library_picture};

/// How many pictures the library keeps of the person.
const KEPT: usize = 2;
/// The sources, with how many pictures each shows, in the order of the boards' art.
const SOURCES: [(BridgeFetchedSource, usize); 2] =
    [(BridgeFetchedSource::Commons, 2), (BridgeFetchedSource::Discogs, 4)];

/// What the sources of a person with kept pictures have answered.
#[derive(Clone, Copy, PartialEq)]
pub enum Sources {
    Answered,
    Asked,
    Unreachable,
}

/// The library of the people boards, in which `person` has two kept pictures, and `sources`.
pub fn pictured(person: &Person, sources: Sources) -> FakeLibrary {
    let library = people::library(person);
    let mut groups = vec![kept(&library, person.name)];
    if sources != Sources::Unreachable {
        for (section, (source, count)) in (1..).zip(SOURCES) {
            groups.push(if sources == Sources::Asked {
                BridgePersonGalleryGroup::Waiting { source }
            } else {
                let picture = |place| shown(&library, person.name, section, source, place);
                let pictures = (1..=count).map(picture).collect();
                BridgePersonGalleryGroup::Source { source, pictures }
            });
        }
    }
    let ids: Vec<_> = groups
        .iter()
        .flat_map(|group| group.pictures())
        .map(|picture| picture.id.clone())
        .collect();
    let mut places = 0..;
    for picture in groups.iter_mut().flat_map(|group| group.pictures_mut()) {
        let at = places.next().expect("each picture has a place");
        picture.neighbours = Some(BridgePersonGalleryNeighbours {
            previous: ids[(at + ids.len() - 1) % ids.len()].clone(),
            next: ids[(at + 1) % ids.len()].clone(),
        });
    }
    let gallery = BridgePersonGallery::Pictures {
        opens_on: groups[0].pictures()[0].clone(),
        shows_strip: true,
        keeps_discogs_line: sources == Sources::Answered,
        groups,
    };
    showing(library, person, gallery)
}

/// The library of the people boards, in which nobody has a picture of `person`.
pub fn unpictured(person: &Person) -> FakeLibrary {
    showing(people::library(person), person, BridgePersonGallery::NoPictures)
}

fn showing(mut library: FakeLibrary, person: &Person, gallery: BridgePersonGallery) -> FakeLibrary {
    let fixtures = Arc::get_mut(&mut library.people).expect("nothing else has the fixtures");
    let id = people::head(person).person_id;
    fixtures.editor.gallery.set(id, vec![Ok(gallery)]);
    library
}

/// The pictures `library` keeps of `name`, the first of them the main one.
fn kept(library: &FakeLibrary, name: &str) -> BridgePersonGalleryGroup {
    let picture = |place| {
        let id = format!("kept-{place}");
        let image = BridgeImageRef {
            id: id.clone(),
            version: "1".into(),
            image_type: BridgeLibraryImageType::PersonPicture,
        };
        answer_library_picture(library, &image, board_portrait(name, 0, place));
        BridgePersonGalleryPicture {
            id,
            image: BridgePersonGalleryImage::Kept { image },
            discogs_page: None,
            neighbours: None,
        }
    };
    BridgePersonGalleryGroup::Library { pictures: (1..=KEPT).map(picture).collect() }
}

/// The picture at `place` (from 1) that `source`, the boards' section `section`, shows of `name`.
fn shown(
    library: &FakeLibrary,
    name: &str,
    section: usize,
    source: BridgeFetchedSource,
    place: usize,
) -> BridgePersonGalleryPicture {
    let url = format!("https://example.invalid/{section}/{place}");
    library.images.answer_source_picture(&url, board_portrait(name, section, place));
    BridgePersonGalleryPicture {
        id: url.clone(),
        image: BridgePersonGalleryImage::Source { source, url },
        discogs_page: (source == BridgeFetchedSource::Discogs)
            .then(|| DISCOGS_PAGE.parse().expect("a valid address")),
        neighbours: None,
    }
}
