import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

@Suite("Release file row")
struct ReleaseFileRowTests {
    @MainActor
    @Test("VoiceOver hears a row's damage and its size with the row's button")
    func theButtonReadsTheDamageAndTheSize() async throws {
        let size = NSSize(width: 480, height: 80)
        try await SnapshotTestSupport.withHostedWindow(
            VStack(spacing: 0) {
                MacReleaseFileRow(
                    name: "notes.txt",
                    size: "4 KB",
                    onOpen: {}
                )
                MacReleaseFileRow(
                    name: "scan.png",
                    size: "6 KB",
                    damage: "Not a picture",
                    onOpen: {}
                )
            }
            .frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let rows =
                try AccessibilityTree.read(
                    of: window,
                    subject: "the file rows"
                )
                .nodes
                .filter { $0.role == NSAccessibility.Role.button.rawValue }
            #expect(rows.map(\.names) == [["notes.txt"], ["scan.png"]])
            #expect(rows.map(\.valueWords) == ["4 KB", "Not a picture, 6 KB"])
        }
    }
}
