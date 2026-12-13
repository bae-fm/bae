import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import Playlists
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The person drags the window's side edge while a playlist's entries are on
/// screen. The list measures where each row is, from top to bottom, so a step
/// of the drag, which changes only the rows' widths, reruns no body of the
/// list.
@MainActor
@Suite("A live resize of a playlist's entries")
struct PlaylistEntryListResizeTests {
    private static let size = NSSize(width: 800, height: 600)

    static func entries() -> [BridgePlaylistEntryRow] {
        (0..<6)
            .map { index in
                BridgePlaylistEntryRow(
                    positionId: "position-\(index)",
                    track: BridgeListedTrack(
                        trackId: "track-\(index)",
                        display: BridgeTrackDisplay(
                            title: "Track Title \(index)",
                            artistLine: .named("Artist Name"),
                            albumId: "album-\(index)",
                            releaseId: "release-\(index)",
                            albumTitle: "Album Title",
                            coverImage: nil
                        ),
                        durationClock: .length(ms: 180_000),
                        durationMs: 180_000,
                        rating: .hidden
                    ),
                    number: UInt64(index + 1),
                    canMoveUp: index > 0,
                    canMoveDown: index < 5
                )
            }
    }

    static func head() -> BridgePlaylistHead {
        BridgePlaylistHead(
            summary: BridgePlaylistSummary(
                card: BridgePlaylistCard(
                    id: "playlist-0",
                    name: "Playlist Name",
                    sharing: .private,
                    trackCount: BridgeCountLabel(
                        key: "core.library.track_count",
                        count: 6
                    ),
                    cover: .grid(covers: [])
                ),
                owner: BridgeMemberRef(
                    member: "member-0",
                    name: "Member Name",
                    initials: "M",
                    avatarVersion: nil
                ),
                yours: true,
                headerSharing: .private,
                totalDuration: nil
            ),
            empty: false
        )
    }

    @Test("a step of the drag reruns no body of the list")
    func resizeRerunsNoBody() async throws {
        let recorder = try HostedResize.counter()
        try await HostedInApp.hosting(
            ScrollView {
                PlaylistEntryList(
                    head: Self.head(),
                    entries: Self.entries(),
                    play: { _ in },
                    remove: { _ in },
                    move: { _, _ in },
                    insert: { _, _ in },
                    reorder: PlaylistReorderDrag()
                )
            }
            .motionRecorder(recorder)
            .frame(maxWidth: .infinity, maxHeight: .infinity),
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let before = try recorder.viewWork.bodies(of: "PlaylistEntryList")
            try await HostedResize.narrow(window, steps: 30, stride: 5)
            try await SnapshotTestSupport.settle(host)
            let reruns =
                try recorder.viewWork.bodies(of: "PlaylistEntryList") - before
            #expect(
                reruns == 0,
                "the list's body ran \(reruns) times for 30 steps"
            )
        }
    }
}
