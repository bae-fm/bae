import FakeCore
import XCTest

@testable import baeAppTestSupport

extension FakeLibrary {
    /// A library whose playlists are the household's (`FakePlaylistState`).
    @MainActor
    static func withPlaylists() -> FakeLibrary {
        FakeLibrary(playlists: .household())
    }

    /// The names of the calls of `line` that start with `prefix`, with their
    /// arguments.
    func calls(startingWith prefix: String) -> [RecordedCall] {
        line.calls.all.filter { $0.name.hasPrefix(prefix) }
    }
}
