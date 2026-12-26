use bae_gpui_bae_kit::{
    theme::ThemeSize, BridgeCoverImageSource, BridgePeopleListRows, BridgePersonSectionKind,
    BridgePictureFit,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_fake_core::FakeImages;
use bae_gpui_library_kit::PersonSeeAll;
use bae_gpui_work_budgets::person_rows_arrive;
use gpui::{Pixels, TestAppContext};

use super::person_stage::{
    albums, albums_from, below, cover, fixtures, list_key, section, works, works_from, PersonStage,
    PERSON,
};

/// Core caps neither a person's work count nor their credits, so the whole list of a prolific
/// composer's works must not build the rows far below the viewport, which would ask for their
/// covers.
#[gpui::test]
fn loads_only_near_the_viewport(cx: &mut TestAppContext) {
    let count = 5_000;
    let kind = BridgePersonSectionKind::Works;
    let mut fixtures = fixtures(vec![section(kind.clone(), count as u64, 5)], Vec::new());
    fixtures.lists.set(list_key(kind.clone()), vec![Ok(works(count, 5, true))]);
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

/// The page of a person's whole list of `kind`, scrolled until the middle of a row is at its
/// top.
fn see_all_in_the_middle(
    kind: BridgePersonSectionKind,
    rows: BridgePeopleListRows,
    prefix: &str,
    cx: &mut TestAppContext,
) -> PersonStage {
    let mut fixtures = fixtures(vec![section(kind.clone(), 60, 4)], Vec::new());
    fixtures.lists.set(list_key(kind.clone()), vec![Ok(rows)]);
    let mut stage = PersonStage::open(fixtures, cx);
    let see_all = PersonSeeAll { person_id: PERSON.into(), section: kind };
    stage.browse.session().update(cx, |session, cx| session.open_see_all(see_all, cx));
    stage.settle(cx);
    let tops = stage.tops(prefix);
    let pitch = next_row(&tops) - tops[0].1;
    stage.scroll_down(pitch * 6.5, cx);
    stage
}

/// The top of the second row of `tops`, whose first texts are the first row's.
fn next_row(tops: &[(String, Pixels)]) -> Pixels {
    tops.iter().find(|(_, top)| *top > tops[0].1).expect("a second row").1
}

/// `rows` of the section `kind` arrive above, core moving the top row past them.
fn arrive_above(
    stage: &mut PersonStage,
    kind: BridgePersonSectionKind,
    arrived: usize,
    rows: BridgePeopleListRows,
    prefix: &str,
    cx: &TestAppContext,
) {
    let (top, _) = stage.reported(kind.clone());
    assert!(top > 0, "the list is scrolled past its first row");
    let before = stage.tops(prefix);
    stage.work.take();
    stage.list_changed(list_key(kind), rows, arrived as i64, cx);
    person_rows_arrive().check(&stage.work.take()).unwrap();
    assert_eq!(stage.tops(prefix), before);
}

#[gpui::test]
fn rows_that_arrive_above_leave_the_top_row_in_place(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::Works;
    let mut stage = see_all_in_the_middle(kind.clone(), works(60, 4, false), "Work Title ", cx);
    let rows = below(works_from(100, 3), works(60, 4, false));
    arrive_above(&mut stage, kind, 3, rows, "Work Title ", cx);
    stage.close();
}

/// A whole row of tiles arrives above.
#[gpui::test]
fn tiles_that_arrive_above_leave_the_top_row_in_place(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::Albums;
    let mut stage = see_all_in_the_middle(kind.clone(), albums(60), "Album Title ", cx);
    let tops = stage.tops("Album Title ");
    let columns = tops.iter().filter(|(_, top)| *top == tops[0].1).count();
    let rows = below(albums_from(100, columns), albums(60));
    arrive_above(&mut stage, kind, columns, rows, "Album Title ", cx);
    stage.close();
}
