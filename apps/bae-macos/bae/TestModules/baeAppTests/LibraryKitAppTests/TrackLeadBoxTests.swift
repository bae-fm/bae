import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import AlbumTracks
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
struct TrackLeadBoxTests {
    private func row(
        current: BridgeCurrentTrackState?,
        hover: Bool,
        onPlay: @escaping () -> Void = {},
        onTogglePlayPause: @escaping () -> Void = {}
    ) -> some View {
        let track = PreviewData.previewTrack(
            title: "Low Tide Hours",
            position: "4",
            durationMs: 303_000,
            current: current
        )
        return MacTrackRow(
            track: track,
            artist: nil,
            positionWidth: MacTrackRow.leadingSlotMinWidth,
            hover: hover,
            rating: .hidden,
            onPlay: onPlay,
            onTogglePlayPause: onTogglePlayPause
        )
        .frame(width: 840, height: 40)
    }

    @Test("Play, Pause and the speaker each give VoiceOver their own box")
    func glyphsHaveTheirOwnBoxes() async throws {
        let size = NSSize(width: 840, height: 200)
        try await SnapshotTestSupport.withHostedWindow(
            VStack(alignment: .leading, spacing: 20) {
                row(current: nil, hover: true)
                row(current: .playing, hover: false)
                row(current: .playing, hover: true)
            }
            .frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let tree = try AccessibilityTree.read(
                of: window,
                subject: "the track rows"
            )
            let glyphs = ["Play", "Now playing", "Pause"]
                .compactMap { name in
                    tree.nodes.first { $0.description == name }
                }
            #expect(glyphs.count == 3)
            // A box all three share is the lead's, not a glyph's. Two glyphs
            // can measure the same: Play and Pause are half a point apart in
            // width, which a display's pixel grid can round away.
            let boxes = Set(glyphs.map { "\($0.width) by \($0.height)" })
            #expect(boxes.count > 1)
        }
    }

    /// The names of the glyphs that VoiceOver reads in the lead of the
    /// playing track's row.
    private func glyphs(hover: Bool) async throws -> [String] {
        var read: [String] = []
        try await HostedComponent.hosting(
            row(current: .playing, hover: hover),
            size: NSSize(width: 840, height: 40)
        ) { component in
            try await component.settle()
            read = try component.elements().flatMap(\.names)
                .filter {
                    ["Play", "Pause", "Now playing", "Paused"].contains($0)
                }
        }
        return read
    }

    @Test("VoiceOver reads one glyph on the current row, hovered and not")
    func currentRowNamesOneGlyph() async throws {
        #expect(try await glyphs(hover: true) == ["Pause"])
        #expect(try await glyphs(hover: false) == ["Now playing"])
    }

    @Test("Play in the lead of the paused track resumes it")
    func playResumesThePausedRow() async throws {
        var asked: [String] = []
        try await HostedComponent.hosting(
            row(
                current: .paused,
                hover: true,
                onPlay: { asked.append("play") },
                onTogglePlayPause: { asked.append("togglePlayPause") }
            ),
            size: NSSize(width: 840, height: 40)
        ) { component in
            try await component.interact(.albumDetail(.resumeFromTrackLead)) {
                try component.click("Play")
            }
        }
        #expect(asked == ["togglePlayPause"])
    }
}
