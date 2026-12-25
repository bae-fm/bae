import AppKit
import SwiftUI
import Testing

@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
@Suite("Title search chip")
struct TitleSearchChipCommitTests {
    /// Return leaves the field, and leaving a changed field searches by both
    /// words: the chip's `FocusState` follows its AppKit field both ways.
    @Test("Return in a changed field searches by the new words")
    func returnCommitsTheTypedWords() async throws {
        let size = NSSize(width: 400, height: 40)
        var searched: [[String]] = []
        try await SnapshotTestSupport.withHostedWindow(
            TitleSearchChip(
                album: "Low Tide Hours",
                artist: "Mara Quill",
                hasTrailing: false,
                onCommit: { searched.append([$0, $1]) },
                trailing: { EmptyView() }
            )
            .frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let artist = try #require(
                SnapshotTestSupport.descendants(of: host)
                    .compactMap { $0 as? NSTextField }
                    .first { $0.stringValue == "Mara Quill" }
            )
            #expect(window.makeFirstResponder(artist))
            try await SnapshotTestSupport.settle(host)

            try HostedInput.type("Ana Vale", in: window)
            try HostedInput.keyDown(.return, in: window)

            try await Wait.untilLaidOut(host) { !searched.isEmpty }
            #expect(searched == [["Low Tide Hours", "Ana Vale"]])
            #expect(artist.currentEditor() == nil)
        }
    }
}
