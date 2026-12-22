import AppKit
import SwiftUI
import Testing

@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeTestSupport

@MainActor
struct TitleSearchChipOffTests {
    /// The fields of a chip in a pane that is off take no typing, as before the
    /// run reaches the search, and their words look the same.
    @Test
    func aPaneThatIsOffDrawsTheWordsAsWaitingOnes() async throws {
        let on = try await picture(chip(isWaiting: false))
        let waiting = try await picture(chip(isWaiting: true))
        let off = try await picture(chip(isWaiting: false).disabled(true))
        #expect(off == waiting)
        #expect(off != on)
    }

    private func chip(isWaiting: Bool) -> some View {
        TitleSearchChip(
            album: "Low Tide Hours",
            artist: "Mara Quill",
            style: .on,
            isWaiting: isWaiting,
            hasTrailing: false,
            onCommit: { _, _ in },
            trailing: { EmptyView() }
        )
    }

    private func picture(_ chip: some View) async throws -> Data {
        try await SnapshotTestSupport.withHostedWindow(
            chip,
            size: NSSize(width: 400, height: 40)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let bitmap = try SnapshotTestSupport.bitmap(of: host)
            return try #require(bitmap.tiffRepresentation)
        }
    }
}
