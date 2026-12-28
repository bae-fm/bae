//! A change to a playlist gives the order that the person asked for, and writes
//! the entries they moved or added and no other.

use super::{keys_between, EntryAtParams, InsertPlaylistEntryParams};
use crate::collections::{BesideEntry, EntryPlace, InsertPlace};
use crate::profiles::Sharing;
use crate::Profiles;
use bae_store::{DbError, Store, WriteStatements};
use rand::{rngs::StdRng, Rng, SeedableRng};
use uuid::Uuid;

/// The id that is `number`th in order, of the random version coven asks of a
/// row's own id.
fn id(number: u128) -> Uuid {
    uuid::Builder::from_random_bytes(number.to_be_bytes()).into_uuid()
}

/// A library with one track and one playlist, and the ids of the entries the
/// test adds to it.
struct Playlist {
    db: Store,
    profiles: Profiles,
    id: Uuid,
    track: String,
    minted: u128,
    _temp: bae_util::test_files::TestFolder,
}

impl Playlist {
    async fn empty() -> Self {
        let (db, _temp) =
            bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
        let records = bae_records::test_fixtures::test_records(&db);
        let track = id(1).to_string();
        bae_records::test_fixtures::album_with_tracks(
            &records,
            (&id(2).to_string(), "Album"),
            &id(3).to_string(),
            &[(&track, "Title")],
        )
        .await;
        let profiles = Profiles::new(db.clone(), coven::FileBudget::for_test());
        let playlist = id(4);
        profiles
            .create_playlist(playlist, "Playlist", Sharing::Private, Vec::new(), Vec::new().into())
            .await
            .unwrap();
        Self { db, profiles, id: playlist, track, minted: 100, _temp }
    }

    /// A playlist with `count` entries, appended together.
    async fn of(count: usize) -> (Self, Vec<Uuid>) {
        let mut playlist = Self::empty().await;
        let entries = playlist.append(count).await;
        (playlist, entries)
    }

    /// `count` ids, each after every one minted before.
    fn mint(&mut self, count: usize) -> Vec<Uuid> {
        (0..count)
            .map(|_| {
                self.minted += 1;
                id(self.minted)
            })
            .collect()
    }

    async fn append(&mut self, count: usize) -> Vec<Uuid> {
        let entries = self.mint(count);
        let tracks = vec![self.track.clone(); count];
        self.profiles
            .append_playlist_entries(self.id, entries.clone(), tracks.into())
            .await
            .unwrap();
        entries
    }

    async fn insert(&mut self, count: usize, place: InsertPlace) -> Vec<Uuid> {
        let entries = self.mint(count);
        let tracks = vec![self.track.clone(); count];
        self.profiles
            .insert_playlist_entries(self.id, entries.clone(), tracks.into(), place)
            .await
            .unwrap();
        entries
    }

    async fn move_entry(&self, entry: Uuid, place: EntryPlace) {
        self.profiles.move_playlist_entry(self.id, entry, place).await.unwrap();
    }

    /// Move `entry` to `place`, and check the order that gives and how many
    /// rows it changed.
    async fn check_move(&self, entry: Uuid, place: EntryPlace, order: &[Uuid], rows: usize) {
        let writes = self.writes().await;
        self.move_entry(entry, place).await;
        assert_eq!(self.order().await, order);
        assert_eq!(self.entry_rows_since(writes).await, rows);
    }

    /// A new entry with the position key `key`.
    async fn entry_at_key(&mut self, key: &str) -> Uuid {
        let entry = self.mint(1)[0];
        let (playlist, track, key) = (self.id.to_string(), self.track.clone(), key.to_string());
        self.db
            .write(move |sql| {
                sql.run(&InsertPlaylistEntryParams {
                    playlist: &playlist,
                    entry: &entry.to_string(),
                    track: &track,
                    key: &key,
                })?;
                Ok::<_, DbError>(())
            })
            .await
            .unwrap();
        entry
    }

    async fn key_of(&self, entry: Uuid) -> String {
        let statement = EntryAtParams { playlist: self.id.to_string(), entry: entry.to_string() };
        let mut rows = self.db.read_rows(statement).await.unwrap();
        rows.pop().expect("the playlist holds the entry").position
    }

    async fn order(&self) -> Vec<Uuid> {
        let entries = self.profiles.playlist_entries(self.id).await.unwrap();
        entries.into_iter().map(|entry| entry.position_id).collect()
    }

    /// How many writes wait to be sent.
    async fn writes(&self) -> usize {
        self.db.queued_write_rows_for_test().await.unwrap().len()
    }

    /// How many entry rows the writes after the first `writes` changed.
    async fn entry_rows_since(&self, writes: usize) -> usize {
        let queued = self.db.queued_write_rows_for_test().await.unwrap();
        queued[writes..].iter().flatten().filter(|row| row.starts_with("playlist_entries")).count()
    }
}

fn before(entry: Uuid) -> BesideEntry {
    BesideEntry::Before(entry)
}

fn after(entry: Uuid) -> BesideEntry {
    BesideEntry::After(entry)
}

/// A playlist of five entries, and their ids.
async fn five() -> (Playlist, [Uuid; 5]) {
    let (playlist, entries) = Playlist::of(5).await;
    (playlist, entries.try_into().expect("five entries were appended"))
}

#[tokio::test]
async fn a_move_up_changes_one_row() {
    let (playlist, [a, b, c, d, e]) = five().await;
    playlist.check_move(c, EntryPlace::Up, &[a, c, b, d, e], 1).await;
}

#[tokio::test]
async fn a_move_down_changes_one_row() {
    let (playlist, [a, b, c, d, e]) = five().await;
    playlist.check_move(c, EntryPlace::Down, &[a, b, d, c, e], 1).await;
}

#[tokio::test]
async fn a_move_to_the_start_changes_one_row() {
    let (playlist, [a, b, c, d, e]) = five().await;
    playlist.check_move(d, EntryPlace::Beside(before(a)), &[d, a, b, c, e], 1).await;
}

#[tokio::test]
async fn a_move_to_the_end_changes_one_row() {
    let (playlist, [a, b, c, d, e]) = five().await;
    playlist.check_move(b, EntryPlace::Beside(after(e)), &[a, c, d, e, b], 1).await;
}

#[tokio::test]
async fn a_move_beside_an_entry_changes_one_row() {
    let (playlist, [a, b, c, d, e]) = five().await;
    playlist.check_move(a, EntryPlace::Beside(after(c)), &[b, c, a, d, e], 1).await;
}

#[tokio::test]
async fn a_move_up_from_the_start_writes_nothing() {
    let (playlist, [a, b, c, d, e]) = five().await;
    playlist.check_move(a, EntryPlace::Up, &[a, b, c, d, e], 0).await;
}

#[tokio::test]
async fn a_move_down_from_the_end_writes_nothing() {
    let (playlist, [a, b, c, d, e]) = five().await;
    playlist.check_move(e, EntryPlace::Down, &[a, b, c, d, e], 0).await;
}

#[tokio::test]
async fn an_insert_and_an_append_change_the_rows_they_add() {
    let (mut playlist, entries) = Playlist::of(3).await;
    let [a, b, c] = entries[..] else { unreachable!() };

    let writes = playlist.writes().await;
    let between = playlist.insert(3, InsertPlace::Beside(after(a))).await;
    let [x, y, z] = between[..] else { unreachable!() };
    assert_eq!(playlist.order().await, [a, x, y, z, b, c]);
    assert_eq!(playlist.entry_rows_since(writes).await, 3);

    let writes = playlist.writes().await;
    let first = playlist.insert(1, InsertPlace::Start).await[0];
    let appended = playlist.append(1).await[0];
    assert_eq!(playlist.order().await, [first, a, x, y, z, b, c, appended]);
    assert_eq!(playlist.entry_rows_since(writes).await, 2);
}

/// Entries `a`, `b`, `twin` and `c`, in that order, where `b` and `twin` have
/// equal keys and so order by id.
async fn equal_keys() -> (Playlist, [Uuid; 4]) {
    let (mut playlist, entries) = Playlist::of(3).await;
    let [a, b, c] = entries[..] else { unreachable!() };
    let key = playlist.key_of(b).await;
    let twin = playlist.entry_at_key(&key).await;
    (playlist, [a, b, twin, c])
}

#[tokio::test]
async fn a_move_before_entries_with_equal_keys_changes_one_row() {
    let (playlist, [a, b, twin, c]) = equal_keys().await;
    playlist.check_move(c, EntryPlace::Beside(before(b)), &[a, c, b, twin], 1).await;
}

#[tokio::test]
async fn a_move_after_entries_with_equal_keys_changes_one_row() {
    let (playlist, [a, b, twin, c]) = equal_keys().await;
    playlist.check_move(a, EntryPlace::Beside(after(twin)), &[b, twin, a, c], 1).await;
}

/// No key is between the two, so the second takes a new key too.
#[tokio::test]
async fn a_move_between_entries_with_equal_keys_changes_two_rows() {
    let (playlist, [a, b, twin, c]) = equal_keys().await;
    playlist.check_move(c, EntryPlace::Beside(after(b)), &[a, b, c, twin], 2).await;
}

#[tokio::test]
async fn an_insert_between_entries_with_equal_keys() {
    let (mut playlist, entries) = Playlist::of(1).await;
    let a = entries[0];
    let key = playlist.key_of(a).await;
    let second = playlist.entry_at_key(&key).await;
    let third = playlist.entry_at_key(&key).await;

    let writes = playlist.writes().await;
    let added = playlist.insert(2, InsertPlace::Beside(before(second))).await;
    let [x, y] = added[..] else { unreachable!() };
    assert_eq!(playlist.order().await, [a, x, y, second, third]);
    assert_eq!(playlist.entry_rows_since(writes).await, 4);
}

/// One of `entries`.
fn any(rng: &mut StdRng, entries: &[Uuid]) -> Uuid {
    entries[rng.random_range(0..entries.len())]
}

/// `BesideEntry` before or after `entry`, and the index in `entries` it names.
fn any_side(rng: &mut StdRng, entries: &[Uuid], entry: Uuid) -> (BesideEntry, usize) {
    let index = entries.iter().position(|each| *each == entry).unwrap();
    match rng.random_bool(0.5) {
        true => (before(entry), index),
        false => (after(entry), index + 1),
    }
}

/// Random moves, inserts, appends and entries with equal keys give the order
/// that a plain list gives.
#[tokio::test]
async fn random_changes_give_the_order_of_a_list() {
    let rng = &mut StdRng::seed_from_u64(0);
    let mut playlist = Playlist::empty().await;
    let mut list = playlist.append(4).await;
    for step in 0..150 {
        match rng.random_range(0..8) {
            0 => list.extend(playlist.append(rng.random_range(1..3)).await),
            1 => {
                let added = playlist.insert(rng.random_range(1..4), InsertPlace::Start).await;
                list.splice(0..0, added);
            }
            2 => {
                let beside = any(rng, &list);
                let (place, at) = any_side(rng, &list, beside);
                let count = rng.random_range(1..4);
                let added = playlist.insert(count, InsertPlace::Beside(place)).await;
                list.splice(at..at, added);
            }
            // An entry with the key of another. Its id is the highest, so it
            // goes after each entry that has the key.
            3 => {
                let source = rng.random_range(0..list.len());
                let key = playlist.key_of(list[source]).await;
                let entry = playlist.entry_at_key(&key).await;
                let mut at = source + 1;
                while at < list.len() && playlist.key_of(list[at]).await == key {
                    at += 1;
                }
                list.insert(at, entry);
            }
            4 => {
                let entry = any(rng, &list);
                let from = list.iter().position(|each| *each == entry).unwrap();
                let (place, to) = match rng.random_bool(0.5) {
                    true => (EntryPlace::Up, from.saturating_sub(1)),
                    false => (EntryPlace::Down, (from + 1).min(list.len() - 1)),
                };
                playlist.move_entry(entry, place).await;
                list.remove(from);
                list.insert(to, entry);
            }
            _ => {
                let entry = any(rng, &list);
                let mut others = list.clone();
                others.retain(|each| *each != entry);
                let beside = any(rng, &others);
                let (place, at) = any_side(rng, &others, beside);
                playlist.move_entry(entry, EntryPlace::Beside(place)).await;
                others.insert(at, entry);
                list = others;
            }
        }
        assert_eq!(playlist.order().await, list, "step {step}");
    }
}

/// 10,000 appends make a key of 4 characters, and 1,000 inserts at one spot
/// one of about 200.
#[test]
fn how_long_keys_get() {
    let one = |lower: Option<&str>, upper: Option<&str>| {
        keys_between(lower, upper, 1).unwrap().pop().unwrap()
    };
    let mut last = one(None, None);
    for _ in 0..10_000 {
        let next = one(Some(&last), None);
        assert!(next > last);
        last = next;
    }
    assert_eq!(last.len(), 4);

    let first = one(None, None);
    let second = one(Some(&first), None);
    // Each insert just after one entry, then each just before one.
    let mut nearest = second.clone();
    for _ in 0..1_000 {
        nearest = one(Some(&first), Some(&nearest));
    }
    let after_one = nearest.len();
    let mut nearest = first.clone();
    for _ in 0..1_000 {
        nearest = one(Some(&nearest), Some(&second));
    }
    assert_eq!((after_one, nearest.len()), (169, 202));
}
