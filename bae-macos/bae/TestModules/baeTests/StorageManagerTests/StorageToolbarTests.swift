import BaeKit
import SwiftUI
import Testing

@testable import StorageManager

/// What the toolbar's filter control writes and reports.
@MainActor
private final class Chosen {
    var filter = BridgeStorageFilter.local
    var unknownSegments: [Int] = []

    var controls: MacStorageToolbar.Controls {
        .active(
            filter: Binding(
                get: { self.filter },
                set: { self.filter = $0 }
            ),
            search: .constant(""),
            inspectorPresented: .constant(false),
            unknownSegment: { self.unknownSegments.append($0) }
        )
    }
}

@Suite("The Storage Manager's filter control")
struct StorageToolbarTests {
    @MainActor
    @Test("a segment that names no filter is reported and leaves the filter")
    func unknownSegmentKeepsTheFilter() {
        let chosen = Chosen()

        chosen.controls.selectedSegment.wrappedValue = 3

        #expect(chosen.filter == .local)
        #expect(chosen.unknownSegments == [3])
    }
}
