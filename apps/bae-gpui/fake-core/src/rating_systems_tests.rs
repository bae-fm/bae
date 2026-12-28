use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::LibrarySessionHandle;
use bae_gpui_services::rating_systems_store::RatingSystemsCalls;

use crate::fake_core_contract::{change, host, open};

#[test]
fn rating_system() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let ratings = &settings.ratings;
    change(
        handle.answers(),
        "set_rating_system",
        ratings.subscribe_rating_systems(),
        || ratings.clone().set_rating_system(BridgeRatedItems::Albums, BridgeRatingSystem::Heart),
        |row, ()| assert_eq!(row.albums, BridgeRatingSystem::Heart),
    );
}
