//! The folder lightbox keeps only the file id the person moved to, and draws the image and its
//! neighbors that core's read answers for it.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    BridgeFileVersion, BridgeFolderImageFocus, BridgeFolderImageNeighbors, BridgeFolderImages,
    BridgeFolderImagesRequest, BridgeFolderImagesSnapshot, BridgeMappingImage,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeImportPictures, OwedAnswers};
use bae_gpui_services::{
    folder_images_lightbox::FolderImagesLightbox, lightbox_place::LightboxNeighbors,
};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, TestAppContext};

use bae_gpui_bae_kit_services::ImportPictureReads;

const KEY: &[u8] = b"candidate";

struct Test {
    line: OwedAnswers,
    count: UnansweredCount,
    settling: Settling,
    pictures: Rc<FakeImportPictures>,
    lightbox: Entity<FolderImagesLightbox>,
}

/// The images `names` names as core answers a request that focuses `focus`.
fn answer(names: &[&str], focus: &str) -> BridgeFolderImagesSnapshot {
    let images = names
        .iter()
        .map(|name| BridgeMappingImage {
            file_id: (*name).into(),
            name: (*name).into(),
            file: BridgeFileVersion { path: name.as_bytes().to_vec(), size: 1, modified_at_ns: 0 },
        })
        .collect::<Vec<_>>();
    let index = names.iter().position(|name| *name == focus).expect("the folder has the image");
    let count = names.len();
    BridgeFolderImagesSnapshot {
        request: Some(BridgeFolderImagesRequest {
            candidate_key: KEY.to_vec(),
            focus: Some(focus.into()),
        }),
        images: Some(BridgeFolderImages {
            focus: Some(BridgeFolderImageFocus {
                image: images[index].clone(),
                neighbors: Some(BridgeFolderImageNeighbors {
                    previous: names[(index + count - 1) % count].into(),
                    next: names[(index + 1) % count].into(),
                }),
            }),
            images,
        }),
    }
}

impl Test {
    fn new(focused: &str, cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let pictures = Rc::new(FakeImportPictures::new(line.clone()));
        let query = pictures.folder_images();
        let strings = cx.new(|_| crate::test_strings::english());
        let lightbox = cx.new(|cx| {
            FolderImagesLightbox::new(
                KEY.to_vec(),
                focused.into(),
                query,
                strings,
                &count,
                Rc::new(|error, _| panic!("{error}")),
                |error| panic!("{error}"),
                cx,
            )
        });
        Self { line, count, settling, pictures, lightbox }
    }

    fn deliver(&self, snapshot: BridgeFolderImagesSnapshot, cx: &TestAppContext) {
        self.pictures.owe_folder_images(snapshot);
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    fn current(&self, cx: &TestAppContext) -> Option<String> {
        self.lightbox.read_with(cx, |lightbox, cx| lightbox.place(cx).map(|place| place.current.id))
    }

    fn items(&self, cx: &TestAppContext) -> Vec<String> {
        self.lightbox.read_with(cx, |lightbox, cx| {
            let place = lightbox.place(cx).expect("the lightbox has an image");
            place.groups.into_iter().flat_map(|group| group.items).map(|item| item.id).collect()
        })
    }

    fn requested(&self) -> Vec<String> {
        self.line
            .calls()
            .into_iter()
            .filter(|call| call.name == "folder_images.set_request")
            .map(|call| call.arguments)
            .collect()
    }
}

#[gpui::test]
fn opens_at_the_clicked_image(cx: &mut TestAppContext) {
    let test = Test::new("b", cx);

    test.deliver(answer(&["a", "b", "c"], "b"), cx);

    assert_eq!(test.current(cx).as_deref(), Some("b"));
    assert_eq!(test.items(cx), ["a", "b", "c"]);
    test.lightbox.read_with(cx, |lightbox, cx| {
        assert_eq!(
            lightbox.place(cx).unwrap().neighbors,
            Some(LightboxNeighbors { previous: "a".into(), next: "c".into() })
        );
    });
}

#[gpui::test]
fn moves_through_core(cx: &mut TestAppContext) {
    let test = Test::new("a", cx);
    test.deliver(answer(&["a", "b", "c"], "a"), cx);

    test.lightbox.update(cx, |lightbox, cx| lightbox.focus("c".into(), cx));
    test.deliver(answer(&["a", "b", "c"], "c"), cx);

    assert_eq!(test.current(cx).as_deref(), Some("c"));
    let requests = ["a", "c"].map(|focus| {
        format!(
            "{:?}",
            Some(BridgeFolderImagesRequest {
                candidate_key: KEY.to_vec(),
                focus: Some(focus.into()),
            })
        )
    });
    assert_eq!(test.requested(), requests);
}

/// A value that answers an earlier image arrives after the person moved on; the lightbox keeps
/// drawing the image the person moved to.
#[gpui::test]
fn skips_an_earlier_answer(cx: &mut TestAppContext) {
    let test = Test::new("a", cx);
    test.lightbox.update(cx, |lightbox, cx| lightbox.focus("c".into(), cx));
    test.deliver(answer(&["a", "b", "c"], "c"), cx);

    test.deliver(answer(&["a", "b", "c"], "a"), cx);
    assert_eq!(test.current(cx).as_deref(), Some("c"));
    test.deliver(answer(&["a", "b", "c", "d"], "c"), cx);

    assert_eq!(test.items(cx).len(), 4);
    assert_eq!(test.current(cx).as_deref(), Some("c"));
}
