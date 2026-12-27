import BaeKit
import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person taps Playlists in their menu on the library's screen. The
/// Playlists screen opens with the library's playlists.
///
/// Spec, §1.1: the person's menu opens Playlists.
final class PersonMenuOpensPlaylistsTests: HostedTestCase {
    @MainActor
    func testThePlaylistsScreenListsThePlaylists() async throws {
        let member = BridgeMemberRef(
            member: "member-1",
            name: "Lena Torvell",
            initials: "LT",
            avatarVersion: nil
        )
        let library = FakeLibrary(people: .fakeAlone(member), playlists: .household())
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Twelve Discs, Wilder Fenn",
            for: self
        )
        try await screen.tap(.button("Your menu"))
        try await screen.checkWork(.openPlaylistsFromMenu, activating: .button("Playlists"))
        _ = try await screen.element(.button(starting: "Night Drive"))
        _ = try await screen.element(.button(starting: "Shared Mix"))
    }
}
