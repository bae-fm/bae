//! The receiver list and empty state the casting screens subscribe to.

use super::*;
use bae_playback::renderer::{CastPicker, CastReceiver};
use bae_playback::tables::PlaybackNowRow;
use bae_playback::{PlaybackChange, RemotePlayback};
use bae_store::test_fixtures::temp_db;
use bae_util::test_channels::HANG_GUARD;

fn receiver(id: &str, name: &str, kind: RendererKind) -> CastReceiver {
    CastReceiver {
        id: id.to_string(),
        name: name.to_string(),
        kind,
        model: None,
        address: format!("10.0.0.{}", id.len()),
        takes_volume: true,
    }
}

/// Playback moving to `receiver`, as playback writes it.
fn cast_to(receiver: &CastReceiver) -> PlaybackChange {
    PlaybackChange::Remote(RemotePlayback::On(receiver.clone()))
}

/// The rows of a list with nothing cast to.
fn found(found: Vec<CastReceiver>) -> Vec<BridgeListedCastReceiver> {
    found
        .into_iter()
        .map(|receiver| BridgeListedCastReceiver {
            receiver: BridgeCastReceiver::from_core(receiver),
            is_casting: false,
        })
        .collect()
}

/// The rows of a list that casts to `casting`, then lists `rest`.
fn casting_then(casting: CastReceiver, rest: Vec<CastReceiver>) -> Vec<BridgeListedCastReceiver> {
    let mut rows = vec![BridgeListedCastReceiver {
        receiver: BridgeCastReceiver::from_core(casting),
        is_casting: true,
    }];
    rows.extend(found(rest));
    rows
}

/// A write replaces the whole list; the list reads by name, then id.
#[tokio::test]
async fn each_write_lists_the_whole_picker_by_name() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let picker = CastPicker::new(db.clone());
    picker
        .show(vec![
            receiver("uuid:tv", "Television", RendererKind::Dlna),
            receiver("cast-1", "Kitchen", RendererKind::Cast),
            receiver("airplay-1", "Kitchen", RendererKind::AirPlay),
        ])
        .await
        .unwrap();
    assert_eq!(
        receivers(&db).await,
        found(vec![
            receiver("airplay-1", "Kitchen", RendererKind::AirPlay),
            receiver("cast-1", "Kitchen", RendererKind::Cast),
            receiver("uuid:tv", "Television", RendererKind::Dlna),
        ])
    );

    picker.show(vec![receiver("cast-1", "Kitchen", RendererKind::Cast)]).await.unwrap();
    assert_eq!(
        receivers(&db).await,
        found(vec![receiver("cast-1", "Kitchen", RendererKind::Cast)])
    );
}

/// A receiver's model, address and whether it takes a volume read back as written, whether it is listed
/// among those found or as the one cast to; no stated model reads back as none.
#[tokio::test]
async fn model_address_and_volume_read_back() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let picker = CastPicker::new(db.clone());
    let modelled = CastReceiver {
        model: Some("Chromecast Audio".to_string()),
        address: "192.168.1.40".to_string(),
        ..receiver("cast-1", "Kitchen", RendererKind::Cast)
    };
    let bare = CastReceiver {
        address: "192.168.1.41".to_string(),
        takes_volume: false,
        ..receiver("uuid:den", "Den", RendererKind::Dlna)
    };
    picker.show(vec![modelled.clone(), bare.clone()]).await.unwrap();
    assert_eq!(receivers(&db).await, found(vec![bare.clone(), modelled.clone()]));

    PlaybackNowRow::new(db.clone()).await.unwrap().apply(&cast_to(&modelled)).await.unwrap();
    assert_eq!(receivers(&db).await, casting_then(modelled, vec![bare]));
}

/// The receiver playback is cast to is listed first, with the kind playback
/// names it by, whether or not the last search found it; a search
/// that finds it lists it once. Once playback leaves it, only what discovery
/// found is listed.
#[tokio::test]
async fn the_receiver_cast_to_comes_first_even_before_discovery_finds_it() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let picker = CastPicker::new(db.clone());
    let mut playback = PlaybackNowRow::new(db.clone()).await.unwrap();
    let kitchen = receiver("airplay-1", "Kitchen", RendererKind::AirPlay);
    let den = receiver("uuid:den", "Den", RendererKind::Dlna);
    let living_room = receiver("cast-1", "Living Room", RendererKind::Cast);
    picker.show(vec![kitchen.clone(), den.clone()]).await.unwrap();

    playback.apply(&cast_to(&living_room)).await.unwrap();
    let casting = casting_then(living_room.clone(), vec![den.clone(), kitchen.clone()]);
    assert_eq!(receivers(&db).await, casting);

    picker.show(vec![kitchen.clone(), living_room, den.clone()]).await.unwrap();
    assert_eq!(receivers(&db).await, casting);

    picker.show(vec![kitchen.clone(), den.clone()]).await.unwrap();
    assert_eq!(receivers(&db).await, casting);

    playback.apply(&PlaybackChange::Remote(RemotePlayback::Local)).await.unwrap();
    assert_eq!(receivers(&db).await, found(vec![den, kitchen]));
}

/// The followed list's next value.
async fn next(
    listed: &mut coven::LiveQuery<Vec<BridgeListedCastReceiver>, DbError>,
) -> Vec<BridgeListedCastReceiver> {
    tokio::time::timeout(HANG_GUARD, listed.next_inline())
        .await
        .expect("the list answers")
        .expect("the list stays open")
        .unwrap()
}

/// The followed list changes as playback moves to a receiver, not only as
/// discovery writes.
#[tokio::test]
async fn the_followed_list_changes_as_playback_moves_to_a_receiver() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let picker = CastPicker::new(db.clone());
    let living_room = receiver("cast-1", "Living Room", RendererKind::Cast);
    picker.show(vec![living_room.clone()]).await.unwrap();
    let mut playback = PlaybackNowRow::new(db.clone()).await.unwrap();
    let mut listed = subscribe(&db);
    assert_eq!(next(&mut listed).await, found(vec![living_room.clone()]));

    playback.apply(&cast_to(&living_room)).await.unwrap();

    assert_eq!(next(&mut listed).await, casting_then(living_room, Vec::new()));
}

/// Opening the library empties the list: no discovery outlives the process
/// that ran it.
#[tokio::test]
async fn opening_empties_the_picker() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let picker = CastPicker::new(db.clone());
    picker.show(vec![receiver("cast-1", "Kitchen", RendererKind::Cast)]).await.unwrap();

    picker.clear().await.unwrap();

    assert_eq!(receivers(&db).await, found(Vec::new()));
}

/// The picker sorts the receivers by name in the device's language, and sorts
/// them again when the language changes: the root order puts ö with o,
/// Swedish puts it after z, and the byte order puts it after every ASCII
/// letter.
#[tokio::test]
async fn receivers_list_by_name_in_the_devices_language() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let picker = CastPicker::new(db.clone());
    let ostra = receiver("cast-1", "Östra rummet", RendererKind::Cast);
    let zon = receiver("cast-2", "Zon", RendererKind::Cast);
    let olle = receiver("cast-3", "Olles rum", RendererKind::Cast);
    picker.show(vec![ostra.clone(), zon.clone(), olle.clone()]).await.unwrap();
    let mut listed = subscribe(&db);
    assert_eq!(next(&mut listed).await, found(vec![olle.clone(), ostra.clone(), zon.clone()]));

    bae_records::test_fixtures::test_records(&db).set_sort_language("sv").await.unwrap();

    assert_eq!(next(&mut listed).await, found(vec![olle, zon, ostra]));
}

/// The followed flag's next value.
async fn next_flag(flag: &mut coven::LiveQuery<bool, DbError>) -> bool {
    tokio::time::timeout(HANG_GUARD, flag.next_inline())
        .await
        .expect("the flag answers")
        .expect("the flag stays open")
        .unwrap()
}

/// The picker lists nothing until a receiver is found or playback is cast to
/// one, and again once both are gone.
#[tokio::test]
async fn the_picker_says_whether_it_lists_nothing() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let picker = CastPicker::new(db.clone());
    let living_room = receiver("cast-1", "Living Room", RendererKind::Cast);
    let mut playback = PlaybackNowRow::new(db.clone()).await.unwrap();
    let mut nothing = subscribe_empty(&db);
    assert!(next_flag(&mut nothing).await);

    picker.show(vec![living_room.clone()]).await.unwrap();
    assert!(!next_flag(&mut nothing).await);

    picker.clear().await.unwrap();
    assert!(next_flag(&mut nothing).await);

    playback.apply(&cast_to(&living_room)).await.unwrap();
    assert!(!next_flag(&mut nothing).await);
}

async fn receivers(db: &Store) -> Vec<BridgeListedCastReceiver> {
    listed_records(db.read_rows(ListedCastReceiversParams {}).await.unwrap()).unwrap()
}
