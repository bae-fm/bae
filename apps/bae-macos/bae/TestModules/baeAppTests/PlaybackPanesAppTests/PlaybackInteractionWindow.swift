import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
enum PlaybackInteractionWindow {
    static func open(
        playing: Bool = false,
        positionMs: Int64 = 5_000,
        volume: Float = 0.25,
        muted: Bool = false,
        repeatMode: BridgeRepeatMode = .off,
        shuffled: Bool = false,
        castEnabled: Bool = false,
        upNext: [BridgeQueueEntry] = [],
        upcoming: [BridgeQueueEntry] = [],
        pane: SidePaneTab? = nil,
        _ body: (FakePlayback, GridWindow) async throws -> Void
    ) async throws {
        try await FakeApp.with(
            albums: FakeAlbumPage.runLibrary(covers: false),
            history: try FakeHistory.runLibrary(),
            config: .fake(castEnabled: castEnabled),
            playlists: FakePlaylistState(),
            prepare: { app in
                if castEnabled { app.handle.fakePlayback.seedCastReceivers([]) }
            }
        ) { app in
            let playback = app.handle.fakePlayback
            playback.oweNowPlaying(
                current,
                playing: playing,
                volume: volume,
                muted: muted
            )
            playback.timeline.owe(line(for: current, at: positionMs))
            playback.queueStatus.owe(
                status(
                    repeatMode: repeatMode,
                    shuffled: shuffled,
                    upNext: upNext,
                    hasContext: !upcoming.isEmpty
                )
            )
            playback.upNext.owe(upNext)
            playback.upcoming = shuffled ? Array(upcoming.reversed()) : upcoming
            try await GridWindow.open(.landscape, on: app) { run in
                try await run.focus()
                if let pane {
                    run.target.uiStore.openSidePane(pane)
                }
                try await run.settled()
                try await body(playback, run)
            }
        }
    }

    static let current = track("Album 40 Track 12-12", id: "track-40-12-12")
    static let previous = track("Album 40 Track 12-11", id: "track-40-12-11")
    static let next = track("Album 40 Track 12-13", id: "track-40-12-13")

    static func track(_ title: String, id: String) -> BridgeListedTrack {
        BridgeListedTrack(
            trackId: id,
            display: BridgeTrackDisplay(
                title: title,
                artistLine: .named("Wilder Fenn"),
                albumId: "album-40",
                releaseId: "release-40",
                albumTitle: "Album 40",
                coverImage: nil
            ),
            durationClock: .length(ms: 200_000),
            durationMs: 200_000,
            rating: .hidden
        )
    }

    static func status(
        repeatMode: BridgeRepeatMode = .off,
        shuffled: Bool = false,
        upNext: [BridgeQueueEntry] = [],
        hasContext: Bool = false
    ) -> BridgeQueueStatus {
        BridgeQueueStatus(
            context: hasContext
                ? BridgePlaybackContext(kind: .release, sourceTitle: "Album 40")
                : nil,
            shuffled: shuffled,
            repeatMode: repeatMode,
            hasNext: hasContext || !upNext.isEmpty,
            hasPrevious: true,
            upNextCount: UInt32(upNext.count),
            isEmpty: !hasContext && upNext.isEmpty
        )
    }

    static func line(
        for track: BridgeListedTrack,
        at position: Int64,
        seeks: UInt64 = 0
    )
        -> BridgePlaybackTimeline
    {
        BridgePlaybackTimeline(
            library: BridgeTimelinePoint(
                trackId: track.trackId,
                positionMs: position,
                durationMs: 200_000,
                moving: false,
                atMs: 0,
                seeks: seeks
            ),
            preview: nil
        )
    }
}

extension FakePlayback {
    func oweNowPlaying(
        _ listed: BridgeListedTrack,
        playing: Bool,
        volume: Float,
        muted: Bool
    ) {
        let track = BridgeNowPlayingTrack(
            track: BridgePlayingTrack(
                trackId: listed.trackId,
                durationMs: listed.durationMs
            ),
            display: .library(track: listed)
        )
        owePlaybackValues(
            BridgePlaybackValues(
                state: playing
                    ? .playing(track: track)
                    : .paused(track: track, reason: .manual),
                volume: volume,
                isMuted: muted,
                remote: .local,
                failure: nil
            )
        )
    }
}

extension GridWindow {
    func checkPlaybackInteraction(
        _ interaction: Interaction,
        calls expected: [RecordedCall] = [],
        answer: () -> Void = {},
        perform: () async throws -> Void,
        shows: () async throws -> Void
    ) async throws {
        let app = try #require(fake)
        let calls = app.line.calls
        try await settled()
        let mark = calls.all.count
        let counter = recorder.viewWork
        try await counting("\(interaction)", counter: counter) {
            try await perform()
            if !expected.isEmpty {
                try await Wait.until(
                    "the core calls \(expected); got \(calls.all.dropFirst(mark))"
                ) {
                    expected.allSatisfy {
                        calls.all.dropFirst(mark).contains($0)
                    }
                }
            }
            answer()
            try await settled("\(interaction) to settle")
        }
        let over = WorkBudgets.overBudget(interaction, counter: counter)
        #expect(
            over.isEmpty,
            "\(interaction):\n\(over.joined(separator: "\n"))"
        )
        for call in expected {
            #expect(calls.all.dropFirst(mark).filter { $0 == call }.count == 1)
        }
        try await shows()
    }

    func windowPoint(_ point: CGPoint) -> CGPoint {
        CGPoint(x: point.x, y: window.frame.height - point.y)
    }

    func accessibleButton(_ name: String) throws -> AXUIElement {
        let buttons = try AccessibilityTree.elements(
            of: window,
            roles: [kAXButtonRole],
            subject: name
        )
        for button in buttons {
            let reader = AccessibilityTree.Reader.self
            if try reader.string(button, kAXTitleAttribute) == name
                || reader.string(button, kAXDescriptionAttribute) == name
            {
                return button
            }
        }
        throw ControlMissing(name: name, role: .button, named: [])
    }

    func playbackAccessibilityNode(_ name: String, role: NSAccessibility.Role)
        throws
        -> AccessibilityTree.Node
    {
        let nodes = try AccessibilityTree.read(of: window, subject: name).nodes
        return try #require(
            nodes.first {
                $0.role == role.rawValue && names($0).contains(name)
            },
            "the window does not show \(name)"
        )
    }
}
