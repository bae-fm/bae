use bae_bridge_albums::{BridgeHearter, BridgeRater};
use bae_bridge_shared::BridgeStars;

use super::{strings, BridgeText};

#[test]
fn raters_line() {
    let raters =
        [BridgeRater::You, BridgeRater::Member { name: "Ana".into(), stars: BridgeStars::Five }];
    assert_eq!(raters.text(&strings("en-US")), "You · Ana rated it 5");
}

#[test]
fn hearters_line() {
    let hearters = [BridgeHearter::You, BridgeHearter::Member { name: "Ana".into() }];
    assert_eq!(hearters.text(&strings("en-US")), "You · Ana hearted it");
}

#[test]
fn no_hearters() {
    let hearters: [BridgeHearter; 0] = [];
    assert!(hearters.text(&strings("en-US")).is_empty());
}
