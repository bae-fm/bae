import AppKit
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import StorageManager
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The Storage manager's window with no library open.
@MainActor
@Suite("The Storage manager with no library", .serialized)
struct StorageManagerNoLibraryTests {
    @Test("The segments, the filter field and the Inspector button are off")
    func noLibraryTurnsTheControlsOff() async throws {
        try await HarnessWindow.open(
            handle: FakeAppHandle(albumRows: []),
            bridging: StorageManagerWindowFrame.bridging,
            configureWindow: StorageManagerWindowFrame.configure,
            screen: { MacStorageWindowNoLibrary() },
            { run in
                try await run.withKeyFocus {
                    try await run.settled("the toolbar to show") {
                        (try? run.editableTextField()) != nil
                    }
                    let nodes = try run.nodes()
                    let segments = try #require(
                        nodes.first { $0.role == kAXRadioGroupRole }
                    )
                    let inspector = try #require(
                        nodes.first { run.names($0).contains("Inspector") }
                    )
                    let field = try run.editableTextField()
                    #expect(!segments.enabled)
                    #expect(!inspector.enabled)

                    let cloud = try #require(
                        nodes.first { run.names($0).contains("Cloud") }
                    )
                    let over = try await run.overBudget(
                        .storageManager(.pressOffToolbar),
                        performing: {
                            try run.click(centerOf: cloud)
                            try run.click(centerOf: inspector)
                            let box = field.convert(field.bounds, to: nil)
                            try HostedInput.click(
                                at: NSPoint(x: box.midX, y: box.midY),
                                in: run.window
                            )
                            try run.type("h")
                        }
                    )

                    // The off field takes no keys, and no segment is chosen
                    // other than the one that was.
                    #expect(!run.isEditingText)
                    #expect(field.stringValue.isEmpty)
                    #expect(
                        AccessibilityTree.selectedRadioNames(
                            in: try run.nodes()
                        )
                            == ["All"]
                    )
                    #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                }
            }
        )
    }
}
