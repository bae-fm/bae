import FakeCore
import XCTest

@testable import IosServices
@testable import baeAppTestSupport

extension HostedScreen {
    /// The Playlists screen over `library`, once it lists Night Drive.
    @MainActor
    static func playlists(
        over library: FakeLibrary,
        for test: XCTestCase
    ) async throws -> HostedScreen {
        try await fakeLibrary(
            library,
            opening: .playlists,
            showing: .button(starting: "Night Drive"),
            for: test
        )
    }

    /// The page of the playlist `id` over `library`, once it shows its
    /// options.
    @MainActor
    static func playlistPage(
        _ id: String,
        over library: FakeLibrary,
        for test: XCTestCase
    ) async throws -> HostedScreen {
        try await fakeLibrary(
            library,
            opening: .playlist(id: id),
            showing: .button("Playlist options"),
            for: test
        )
    }
}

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
