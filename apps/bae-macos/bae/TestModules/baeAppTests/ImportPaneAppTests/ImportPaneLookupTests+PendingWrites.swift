import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// *Import* pressed while core has yet to answer a write of the folder that a
/// command or a drop made. Spec §3.6.
extension ImportPaneLookupTests {
    /// A write of the pane, as the person makes it.
    enum PendingWrite: CaseIterable {
        case sheetPlace, sheetAudio, droppedCover
        case unlink, clearMetadata, resetToFileMetadata

        var call: String {
            switch self {
            case .sheetPlace: "import.setSheetPlace"
            case .sheetAudio: "import.setSheetBinding"
            case .droppedCover: "import.setCandidateCover"
            case .unlink: "import.unlinkCandidateRelease"
            case .clearMetadata: "import.clearCandidateMetadata"
            case .resetToFileMetadata: "import.readCandidateFileTags"
            }
        }

        /// The work of an *Import* pressed before core answers the write.
        fileprivate var importBudget: ImportPaneInteraction {
            switch self {
            case .sheetPlace, .sheetAudio, .droppedCover, .unlink,
                .clearMetadata:
                .importOverPendingWrite
            case .resetToFileMetadata: .importOverPendingReset
            }
        }

        /// Whether an alert says why core refused the write. Core states the
        /// failure of the others on the pane.
        var refusalShowsAnAlert: Bool {
            switch self {
            case .sheetPlace, .sheetAudio, .droppedCover, .clearMetadata: true
            case .unlink, .resetToFileMetadata: false
            }
        }

        @MainActor
        fileprivate func press(in run: HarnessWindow) async throws {
            switch self {
            case .sheetPlace:
                try await run.choose(
                    "Disc 2",
                    fromMenuAt: run.middle(
                        of: "Side or disc",
                        as: .popUpButton
                    )
                )
            case .sheetAudio:
                try await run.choose(
                    MappingFixtures.containerId,
                    fromMenuAt: run.middle(of: "Audio file", as: .popUpButton)
                )
            case .droppedCover:
                try drop(
                    "cover.jpg",
                    on: try run.control("Change cover"),
                    in: run.window
                )
            case .unlink:
                try HostedInput.press(run.control("Unlink"), in: run.window)
            case .clearMetadata:
                try await Self.confirmMetadata("Clear metadata", in: run)
            case .resetToFileMetadata:
                try await Self.confirmMetadata(
                    "Reset to file metadata",
                    in: run
                )
            }
        }

        /// Chooses `command` in the *Metadata* menu and confirms it.
        @MainActor
        private static func confirmMetadata(
            _ command: String,
            in run: HarnessWindow
        ) async throws {
            try await run.choose(
                command,
                fromMenuAt: run.middle(of: "Metadata", as: .popUpButton)
            )
            try await run.settled("\(command) to ask") {
                run.window.attachedSheet != nil
            }
            let alert = try #require(run.window.attachedSheet)
            HostedInput.press(try run.button(command, of: alert))
            try await run.settled("the question to close") {
                run.window.attachedSheet == nil
            }
        }
    }

    /// Drops the folder's image `fileId` on `target`, as a drag from the
    /// pane's gallery does.
    private static func drop(
        _ fileId: String,
        on target: AccessibilityTree.Node,
        in window: NSWindow
    ) throws {
        let drag = ImageDrag(
            fileId: fileId,
            at: HostedInput.point(of: target, in: window, xOffset: 0)
        )
        let content = try #require(window.contentView)
        let destination = try #require(
            SnapshotTestSupport.descendants(of: content)
                .last { view in
                    !view.registeredDraggedTypes.isEmpty
                        && view.bounds.contains(
                            view.convert(drag.draggingLocation, from: nil)
                        )
                },
            "no view under the cover takes a drop"
        )
        try #require(destination.draggingEntered(drag) != [])
        #expect(destination.prepareForDragOperation(drag))
        #expect(destination.performDragOperation(drag))
        destination.concludeDragOperation(drag)
    }

    /// A drag of an image's file id over a point of a window.
    private final class ImageDrag: NSObject, NSDraggingInfo,
        @unchecked Sendable
    {
        let pasteboard = NSPasteboard(
            name: NSPasteboard.Name(UUID().uuidString)
        )
        let location: NSPoint

        @MainActor
        init(fileId: String, at location: NSPoint) {
            self.location = location
            super.init()
            pasteboard.declareTypes([.string], owner: nil)
            #expect(pasteboard.setString(fileId, forType: .string))
        }

        var draggingDestinationWindow: NSWindow? { nil }
        var draggingSourceOperationMask: NSDragOperation { [.copy, .generic] }
        var draggingLocation: NSPoint { location }
        var draggedImageLocation: NSPoint { .zero }
        var draggedImage: NSImage? { nil }
        var draggingPasteboard: NSPasteboard { pasteboard }
        var draggingSource: Any? { nil }
        var draggingSequenceNumber: Int { 0 }
        var draggingFormation: NSDraggingFormation = .default
        var animatesToDestination = false
        var numberOfValidItemsForDrop = 1
        var springLoadingHighlight: NSSpringLoadingHighlight { .none }

        func slideDraggedImage(to _: NSPoint) {}
        func resetSpringLoading() {}
        func enumerateDraggingItems(
            options _: NSDraggingItemEnumerationOptions,
            for _: NSView?,
            classes _: [AnyClass],
            searchOptions _: [NSPasteboard.ReadingOptionKey: Any],
            using _: (NSDraggingItem, Int, UnsafeMutablePointer<ObjCBool>) ->
                Void
        ) {}
    }

    @Test(
        "Import waits for a write core has yet to answer",
        arguments: PendingWrite.allCases
    )
    func anImportWaitsForAPendingWrite(_ write: PendingWrite) async throws {
        try await Self.withPendingWrite(write) { run in
            let start = try run.control("Import")
            let over = try await run.overBudget(
                .importPane(write.importBudget),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                try HostedInput.click(start, in: run.window)
                try await run.settled()
                #expect(run.calls("import.startImport").isEmpty)
                #expect(run.app.line.handOnHeld(call: write.call))
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "Import starts nothing when core refuses a write before it",
        arguments: PendingWrite.allCases
    )
    func anImportAfterARefusedWriteSendsNothing(
        _ write: PendingWrite
    ) async throws {
        try await Self.withPendingWrite(write, refusing: true) { run in
            let start = try run.control("Import")
            let over = try await run.overBudget(
                .importPane(.refuseImportOverPendingWrite),
                settling: "the refusal to show",
                until: {
                    !write.refusalShowsAnAlert
                        || run.window.attachedSheet != nil
                }
            ) {
                try HostedInput.click(start, in: run.window)
                try await run.settled()
                #expect(run.app.line.handOnHeld(call: write.call))
            }
            #expect(run.calls("import.startImport").isEmpty)
            if write.refusalShowsAnAlert {
                try await Self.dismissAlert(in: run)
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Makes `write`, then runs `body` with core's answer to it held.
    private static func withPendingWrite(
        _ write: PendingWrite,
        refusing: Bool = false,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await openInMainWindow(candidate: candidateWithAnUnboundSheet) {
            fake in
            answerPendingWrites(on: fake, refusing: refusing)
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: write.call)
                try await write.press(in: run)
                try await run.settled("the write to be sent") {
                    run.calls(write.call).count == 1
                }
                try await body(run)
            }
        }
    }

    /// The fixture's folder with a CUE sheet that no audio is bound to.
    private static var candidateWithAnUnboundSheet:
        FakeImportCandidates.Candidate
    {
        .init(
            MappingFixtures.reads(
                mapping: MappingFixtures.unboundSheetTable,
                candidateKey: ImportPaneFixture.key,
                folderName: ImportPaneFixture.title
            )
        )
    }

    /// Core's answers to the pane's writes and to the import. A write leaves
    /// the candidate as it was, or throws when `refusing`.
    private static func answerPendingWrites(
        on fake: FakeImport,
        refusing: Bool
    ) {
        if refusing {
            fake.candidates.paneOutcome.change { $0 = .failed }
        }
        fake.candidates.write.change {
            $0 = { command, candidate in
                var after = candidate
                switch command {
                case .setSheetPlace, .setSheetBinding, .setCover,
                    .clearMetadata:
                    if refusing { throw ImportPaneFixture.titleRefusal }
                case .unlinkRelease, .readFileTags:
                    break
                case .startImport:
                    after.head.importStatus = .importing(
                        step: ImportPaneFixture.importStep
                    )
                default:
                    throw ImportPaneFixture.unexpected(command)
                }
                return after
            }
        }
    }
}
