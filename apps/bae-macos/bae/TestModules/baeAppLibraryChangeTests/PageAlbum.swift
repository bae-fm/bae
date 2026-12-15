/// The albums of this bundle's library that the album page's tests read
/// (apps/bae-macos/app-tests-library.py), each with four tracks of half a minute.
enum PageAlbum {
    /// Played and queued, and left as it was.
    static let played = "Album 41"
    static let rated = "Album 42"
    static let ratingCleared = "Album 43"
    static let hearted = "Album 44"
    static let unhearted = "Album 45"
    /// Each of its tracks is rated by one test.
    static let trackRated = "Album 46"
    /// Holds a second release.
    static let primaryChanged = "Album 47"
    /// Holds a second release.
    static let releaseDeleted = "Album 48"
    static let deleted = "Album 49"
}
