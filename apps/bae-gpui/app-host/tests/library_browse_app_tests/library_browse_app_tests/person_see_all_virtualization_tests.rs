use bae_gpui_bae_kit::{
    theme::ThemeSize, BridgeCoverImageSource, BridgePersonSectionKind, BridgePictureFit,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_fake_core::FakeImages;
use bae_gpui_library_kit::PersonSeeAll;
use gpui::TestAppContext;

use super::person_stage::{cover, fixtures, list_key, section, works, PersonStage, PERSON};

/// Core caps neither a person's work count nor their credits, so the whole list of a prolific
/// composer's works must not build the rows far below the viewport, which would ask for their
/// covers.
#[gpui::test]
fn loads_only_near_the_viewport(cx: &mut TestAppContext) {
    let count = 5_000;
    let kind = BridgePersonSectionKind::Works;
    let mut fixtures = fixtures(vec![section(kind.clone(), count as u64, 5)], Vec::new());
    fixtures.lists.set(list_key(kind.clone()), vec![Ok(works(count, true))]);
    let pixels = ImageStore::<FakeImages>::pixel_width(ThemeSize::ROW_ARTWORK.into(), 1.);
    let covers = |images: &FakeImages| {
        for number in 0..count {
            let source = BridgeCoverImageSource::Library { image: cover(number) };
            images.answer_image(
                &ImageContent::Picture(source),
                pixels,
                BridgePictureFit::Cover,
                Ok(None),
            );
        }
    };
    let mut stage = PersonStage::open_with(fixtures, covers, cx);
    let see_all = PersonSeeAll { person_id: PERSON.into(), section: kind };
    stage.browse.session().update(cx, |session, cx| session.open_see_all(see_all, cx));
    stage.settle(cx);
    let requested: std::collections::BTreeSet<String> =
        stage.calls("fetch_library_image_bytes").into_iter().collect();
    assert!((1..100).contains(&requested.len()), "{} covers asked for", requested.len());
    stage.close();
}
