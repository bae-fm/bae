import AppKit
import FakeCore
import Testing

@testable import BaeKitViews
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// Spec, §3.1: a folder that a person drops on the window goes to Import once,
/// whichever section of the window takes the drop.
@MainActor
@Suite("Folder drops on the main window", .serialized)
struct FolderDropTests {
    /// The section the window shows as the folder is dropped.
    enum DroppedOn: CaseIterable, Sendable {
        case library
        case importing

        var budget: baeWorkBudgets.Interaction {
            switch self {
            case .library: .mainWindow(.dropFolderOnLibrary)
            case .importing: .mainWindow(.dropFolderOnImport)
            }
        }
    }

    @Test(
        "A folder dropped on the window is added once",
        arguments: DroppedOn.allCases
    )
    func aFolderDroppedOnTheWindowIsAddedOnce(on section: DroppedOn)
        async throws
    {
        // What a person drags lies outside the library.
        let parent = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent(UUID().uuidString)
        let folder = parent.appendingPathComponent("Low Tide Hours")
        try FileManager.default.createDirectory(
            at: folder,
            withIntermediateDirectories: true
        )
        defer {
            #expect(throws: Never.self) {
                try FileManager.default.removeItem(at: parent)
            }
        }

        try await GridWindow.openFake(.landscape) { run in
            if section == .importing { try await run.showImport() }
            let drag = FakeDrag(
                payload: folder.absoluteString,
                type: .fileURL,
                operations: [.copy, .generic],
                at: run.inWindow(CGPoint(x: 700, y: 400))
            )
            try await run.checkInteraction(
                section.budget,
                on: run.app.line,
                call: RecordedCall(
                    "import.addWatchedFolder",
                    Data(folder.path.utf8).base64EncodedString()
                ),
                answer: {}
            ) {
                try drag.drop(in: run.window)
            }
            #expect(run.target.uiStore.activeSection == .importing)
        }
    }
}
