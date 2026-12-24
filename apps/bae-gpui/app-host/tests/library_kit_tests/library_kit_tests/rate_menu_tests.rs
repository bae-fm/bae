//! The Rate submenu of a track's menu and an album's.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_album_tracks::{Rate, RateMenu};
use bae_gpui_bae_kit::{BridgeRater, BridgeStars};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry};
use gpui::TestAppContext;

use crate::test_strings::english;

fn submenu(stars: Option<BridgeStars>, raters: &[BridgeRater], rate: Rate) -> Rc<[MenuEntry]> {
    let entry = RateMenu { stars, raters, rate }.entry(&english());
    let MenuEntry::Submenu(submenu) = entry else { panic!("Rate is a submenu") };
    assert_eq!(submenu.title, "Rate");
    submenu.entries
}

fn lines(entries: &[MenuEntry]) -> Vec<&GpuiMenuItem> {
    entries
        .iter()
        .filter_map(|entry| match entry {
            MenuEntry::Item(item) => Some(item),
            _ => None,
        })
        .collect()
}

#[gpui::test]
fn lists_stars(_cx: &mut TestAppContext) {
    let items = submenu(Some(BridgeStars::Four), &[], Rc::new(|_, _, _| {}));
    let rows: Vec<_> =
        lines(&items).iter().map(|item| (item.title.to_string(), item.checked)).collect();
    assert_eq!(
        rows,
        [
            ("5 of 5 stars", false),
            ("4 of 5 stars", true),
            ("3 of 5 stars", false),
            ("2 of 5 stars", false),
            ("1 of 5 stars", false),
            ("Clear rating", false),
        ]
        .map(|(title, checked)| (title.to_owned(), checked))
    );
}

#[gpui::test]
fn clear_rating(cx: &mut TestAppContext) {
    let rated = Rc::<RefCell<Vec<Option<BridgeStars>>>>::default();
    let unrated = submenu(None, &[], Rc::new(|_, _, _| {}));
    assert!(!lines(&unrated).last().unwrap().enabled);

    let ratings = rated.clone();
    let items = submenu(
        Some(BridgeStars::Two),
        &[],
        Rc::new(move |stars, _, _| ratings.borrow_mut().push(stars)),
    );
    let items = lines(&items);
    let clear = items.last().unwrap();
    assert!(clear.enabled);
    let cx = cx.add_empty_window();
    cx.update(|window, cx| {
        (clear.choose)(window, cx);
        (items[0].choose)(window, cx);
    });
    assert_eq!(*rated.borrow(), [None, Some(BridgeStars::Five)]);
}

#[gpui::test]
fn leads_with_who_rated(_cx: &mut TestAppContext) {
    let raters =
        [BridgeRater::You, BridgeRater::Member { name: "Ana".into(), stars: BridgeStars::Five }];
    let items = submenu(Some(BridgeStars::Four), &raters, Rc::new(|_, _, _| {}));
    let MenuEntry::Item(line) = &items[0] else { panic!("a line leads the submenu") };
    assert_eq!(line.title, "You · Ana rated it 5");
    assert!(!line.enabled);
    assert!(matches!(items[1], MenuEntry::Divider));
}
