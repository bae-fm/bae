use gpui::{px, Pixels, TestAppContext};

use crate::grid_fixture::{album, opening_budget, scroll_budget, Albums, GridFixture};

/// How far one turn of the wheel scrolls.
const STEP: Pixels = px(150.);

/// Three artists' albums, with album 20 credited to all three.
fn shared_by_three_artists() -> Albums {
    let of = |numbers: &[usize], artist: &str| {
        numbers.iter().map(|number| album(*number, artist)).collect::<Vec<_>>()
    };
    let groups = vec![
        ("artist-1".into(), of(&[1, 2, 3, 4, 5, 20], "artist-1")),
        ("artist-2".into(), of(&[20, 6, 7, 8, 9, 10], "artist-2")),
        ("artist-3".into(), of(&[20, 11, 12, 13, 14, 15], "artist-3")),
    ];
    let flat = (1..=15).chain([20]).map(|number| album(number, "artist-1")).collect();
    Albums { flat, groups }
}

/// Turn the wheel by `step` until the grid stops, checking that no draw moves
/// the scroll but by the wheel. Answers where the scroll stops.
fn sweep(fixture: &mut GridFixture, from: Pixels, step: Pixels) -> Pixels {
    let mut at = from;
    // The list takes fewer turns than this from one end to the other.
    for _ in 0..30 {
        fixture.offsets.borrow_mut().clear();
        fixture.within(scroll_budget(), |fixture| fixture.scroll(f32::from(step)));
        let offsets = fixture.offsets.borrow().clone();
        let [next] = offsets[..] else {
            assert_eq!(offsets, [], "one turn of the wheel moves the scroll once");
            return at;
        };
        let moved = next - at;
        assert!(
            moved == step
                || (moved.abs() < step.abs() && (moved > Pixels::ZERO) == (step > Pixels::ZERO)),
            "the wheel turned {step:?} from {at:?} and the scroll went to {next:?}",
        );
        at = next;
    }
    panic!("the grid did not reach the end of its list");
}

async fn scroll_both_ways(open_shared: bool) {
    let mut fixture = GridFixture::open(shared_by_three_artists()).await;
    fixture.group_and_scroll_to_top();
    if open_shared {
        fixture.within(opening_budget("Press a card"), |fixture| {
            fixture.click("album-card-album-20-artist-1");
        });
    }
    let end = sweep(&mut fixture, Pixels::ZERO, STEP);
    assert!(end > STEP, "the list is longer than the view");
    assert_eq!(sweep(&mut fixture, end, -STEP), Pixels::ZERO);
    fixture.finish();
}

#[gpui::test]
async fn with_no_album_open(_cx: &mut TestAppContext) {
    scroll_both_ways(false).await;
}

#[gpui::test]
async fn with_the_shared_album_open(_cx: &mut TestAppContext) {
    scroll_both_ways(true).await;
}
