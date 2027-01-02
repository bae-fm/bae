//! The `playback_level` row: what each write leaves in it and answers.

use super::*;

async fn library() -> (Store, bae_util::test_files::TestFolder) {
    bae_store::test_fixtures::temp_db(crate::TEST_SCHEMA).await
}

fn level(volume: f32, is_muted: bool) -> PlaybackLevel {
    PlaybackLevel { volume: Volume::new(volume).unwrap(), is_muted }
}

/// A write answers the level the row then says: the volume the person set stays
/// under a mute, and is what unmuting plays at.
#[tokio::test]
async fn a_mute_keeps_the_volume_that_unmuting_plays_at() {
    let (db, _tmp) = library().await;
    assert_eq!(playback_level(&db).await.unwrap(), level(1.0, false));
    let quiet = Volume::new(0.4).unwrap();

    assert_eq!(set_volume(&db, quiet).await.unwrap(), level(0.4, false));
    let muted = set_muted(&db, true).await.unwrap().expect("the mute is a change");
    assert_eq!(muted, level(0.4, true));
    assert_eq!(muted.audible(), Volume::SILENT);
    assert_eq!(playback_level(&db).await.unwrap(), muted);
    assert_eq!(set_muted(&db, true).await.unwrap(), None, "a mute twice changes nothing");

    let unmuted = set_muted(&db, false).await.unwrap().expect("the unmute is a change");
    assert_eq!(unmuted.audible(), quiet);
    assert_eq!(playback_level(&db).await.unwrap(), unmuted);
}

/// A volume above zero lifts a mute, and zero leaves it.
#[tokio::test]
async fn a_volume_above_zero_unmutes_and_zero_does_not() {
    let (db, _tmp) = library().await;
    set_muted(&db, true).await.unwrap();

    assert_eq!(set_volume(&db, Volume::SILENT).await.unwrap(), level(0.0, true));
    assert_eq!(set_volume(&db, Volume::new(0.3).unwrap()).await.unwrap(), level(0.3, false));
}
