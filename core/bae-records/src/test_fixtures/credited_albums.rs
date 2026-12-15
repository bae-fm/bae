//! Four albums whose credits sort them in an order their titles do not.

use super::library::RecordsFixture;

pub const PERSON_A: &str = "3d0f8a52-6c1e-4b8e-9a51-0f6f1e2c7a01";
pub const PERSON_B: &str = "3d0f8a52-6c1e-4b8e-9a51-0f6f1e2c7a02";
pub const PERSON_C: &str = "3d0f8a52-6c1e-4b8e-9a51-0f6f1e2c7a03";
pub const ARTIST_VARIOUS: &str = "3d0f8a52-6c1e-4b8e-9a51-0f6f1e2c7a04";
pub const ALBUM_A: &str = "5a7c2e10-91b3-4f6d-8e2a-1c0b9d8e7f01";
pub const ALBUM_AB: &str = "5a7c2e10-91b3-4f6d-8e2a-1c0b9d8e7f02";
pub const ALBUM_AC: &str = "5a7c2e10-91b3-4f6d-8e2a-1c0b9d8e7f03";
pub const ALBUM_VARIOUS: &str = "5a7c2e10-91b3-4f6d-8e2a-1c0b9d8e7f04";

/// Artists A, B, C and Various Artists, and four albums: "Third" credited to
/// A alone, "First" to A then B, "Second" to A then C (titles that do not
/// sort the albums the way their credits do), and a compilation credited to
/// Various Artists whose one track carries its own credit, C, and whose other
/// track has none. Each album holds one release.
pub fn credited_albums() -> RecordsFixture {
    let compilation_release = "9e2d4c6b-8a0f-4e1d-b3c5-7a9b1d3f5e04";
    let track_credited = "d4b6f8a0-1c3e-4a5c-9e1a-3c5e7a9c1e01";
    RecordsFixture::new()
        .artist(PERSON_A, "Artist A")
        .artist(PERSON_B, "Artist B")
        .artist(PERSON_C, "Artist C")
        .artist(ARTIST_VARIOUS, "Various Artists")
        .album(ALBUM_A, "Third", None, &[PERSON_A])
        .album(ALBUM_AB, "First", None, &[PERSON_A, PERSON_B])
        .album(ALBUM_AC, "Second", None, &[PERSON_A, PERSON_C])
        .album(ALBUM_VARIOUS, "Compilation", None, &[ARTIST_VARIOUS])
        .compilation(ALBUM_VARIOUS)
        .release(ALBUM_A, "9e2d4c6b-8a0f-4e1d-b3c5-7a9b1d3f5e01")
        .release(ALBUM_AB, "9e2d4c6b-8a0f-4e1d-b3c5-7a9b1d3f5e02")
        .release(ALBUM_AC, "9e2d4c6b-8a0f-4e1d-b3c5-7a9b1d3f5e03")
        .release(ALBUM_VARIOUS, compilation_release)
        .tracks(
            compilation_release,
            &[
                (track_credited, "Track Credited"),
                ("d4b6f8a0-1c3e-4a5c-9e1a-3c5e7a9c1e02", "Track Uncredited"),
            ],
        )
        .track_credits(track_credited, &[PERSON_C])
}

/// Two albums: "Album Title Empty", credited to no one, and "Album Title
/// Extra", credited to Artist Name First, then Artist Name Second. Each album
/// holds one release.
pub fn albums_with_and_without_credits() -> RecordsFixture {
    let (first, second) =
        ("7e7d8df5-8292-4287-80be-7abd24f5a992", "863911c6-a6b6-40a7-8096-b85eb877f7c7");
    let (empty, extra) =
        ("f6506bc5-0b41-44de-862f-1668e72c08c6", "049faa5b-52d9-4109-832b-f6853740c876");
    RecordsFixture::new()
        .artist(first, "Artist Name First")
        .artist(second, "Artist Name Second")
        .album(empty, "Album Title Empty", Some(2026), &[])
        .album(extra, "Album Title Extra", Some(2026), &[first, second])
        .release(empty, "7c3d0881-e6d0-4252-8075-709b2282bcc1")
        .release(extra, "ba00ebe0-da50-428a-8ceb-2389d9a9f232")
}
