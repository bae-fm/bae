import AppKit
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The album of this bundle's library that the album page's tests read
/// (apps/bae-macos/app-tests-library.py), which the tests that open the page
/// alone read over a fake core (`fake()`). No test changes it.
enum PageAlbum {
    /// Holds a second release, and its first track performs a work.
    static let title = "Album 30"
    static let track = "Album 30 Track 1"
    static let otherTrack = "Album 30 Other 1"
    static let artist = "Artist"
    static let work = "Work Title"
    static let composer = "Composer"
}
