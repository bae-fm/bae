//! Several pressings of one album offer the way to answer without saying which; a list core
//! says is not that offers none.

use bae_gpui_bae_kit::BridgeIdentifyState;
use bae_gpui_services::identify_state::IdentifyFacts;

#[test]
fn several_pressings_of_one_album_offer_not_sure() {
    let shared = BridgeIdentifyState::Found {
        run: None,
        track_count: 11,
        narrowed_out_count: 0,
        folder_check: None,
        offers_shared_album: true,
        cover_failure: None,
    };
    assert!(shared.offers_shared_album());

    let disagreeing = BridgeIdentifyState::Failed {
        run: None,
        failure_lines: None,
        narrowed_out_count: 0,
        offers_shared_album: false,
    };
    assert!(!disagreeing.offers_shared_album());
}
