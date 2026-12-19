import AppKit
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The names of the album that the tests of the page alone read over a fake
/// core (`fake()`).
enum PageAlbum {
    /// Holds a second release, and its first track performs a work.
    static let title = "Album 30"
    static let track = "Album 30 Track 1"
    static let otherTrack = "Album 30 Other 1"
    static let artist = "Artist"
    static let work = "Work Title"
    static let composer = "Composer"
}
