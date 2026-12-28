import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// *Clear metadata* and the cover that a picture dropped on the folder's cover
/// makes, in each order. Spec §3.6.
extension ImportPaneWriteTests {
    /// Where the person picks *Clear metadata*: the pane's *Metadata* menu,
    /// or the menu of the folder's row.
    enum ClearPlace: CaseIterable {
        case pane, listRow

        var call: String {
            switch self {
            case .pane: PendingWrite.clearMetadata.call
            case .listRow: ImportPaneWriteTests.listActionCall
            }
        }

        fileprivate var budget: ImportPaneInteraction {
            switch self {
            case .pane: .writeClearAfterDroppedCover
            case .listRow: .writeListClearAfterDroppedCover
            }
        }

        /// The work of core's answer to a *Clear metadata*, after which a
        /// picture dropped on the cover meanwhile is sent.
        fileprivate var droppedCoverBudget: ImportPaneInteraction {
            switch self {
            case .pane: .writeDroppedCoverAfterClear
            case .listRow: .writeDroppedCoverAfterListClear
            }
        }

        @MainActor
        fileprivate func clear(in run: HarnessWindow) async throws {
            switch self {
            case .pane:
                try await PendingWrite.clearMetadata.press(in: run)
            case .listRow:
                try await ImportPaneWriteTests.confirm(.clearMetadata, in: run)
                try await run.settled("the question to close") {
                    run.window.attachedSheet == nil
                }
            }
            try await run.settled()
        }
    }

    @Test(
        "Clear metadata is sent once core answered the cover dropped before it",
        arguments: ClearPlace.allCases
    )
    func aClearGoesAfterTheDroppedCover(_ place: ClearPlace) async throws {
        let drop = PendingWrite.droppedCover
        try await Self.withPendingWrite(
            drop,
            offering: Self.offeringClear(refusingCovers: false)
        ) { run in
            try await place.clear(in: run)
            #expect(run.calls(place.call).isEmpty)
            let over = try await run.overBudget(
                .importPane(place.budget),
                settling: "Clear metadata to be sent",
                until: { run.calls(place.call).count == 1 }
            ) {
                #expect(run.app.line.handOnHeld(call: drop.call))
            }
            try await run.settled()
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "Clear metadata does nothing when core refuses the cover dropped before it",
        arguments: ClearPlace.allCases
    )
    func aClearBehindARefusedCoverSendsNothing(
        _ place: ClearPlace
    ) async throws {
        let drop = PendingWrite.droppedCover
        let refusal = try #require(
            DisplayError(ImportPaneFixture.titleRefusal)
        )
        try await Self.withPendingWrite(
            drop,
            offering: Self.offeringClear(refusingCovers: true)
        ) { run in
            try await place.clear(in: run)
            let over = try await run.overBudget(
                .importPane(.refuseClearOverDroppedCover),
                settling: "the refusal to show",
                until: { run.window.attachedSheet != nil }
            ) {
                #expect(run.app.line.handOnHeld(call: drop.call))
            }
            try await run.settled()
            #expect(run.calls(place.call).isEmpty)
            try await run.closeAlert(saying: refusal.line)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "A cover dropped after Clear metadata is sent once core answered it",
        arguments: ClearPlace.allCases
    )
    func aCoverDroppedAfterAClearGoesAfterIt(
        _ place: ClearPlace
    ) async throws {
        let drop = PendingWrite.droppedCover
        try await Self.withOwedClear(place) { run in
            try await drop.press(in: run)
            try await run.settled()
            #expect(run.calls(drop.call).isEmpty)
            let over = try await run.overBudget(
                .importPane(place.droppedCoverBudget),
                settling: "the cover to be sent",
                until: { run.calls(drop.call).count == 1 }
            ) {
                #expect(run.app.line.handOnHeld(call: place.call))
            }
            try await run.settled()
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A cover picked after Clear metadata is sent once core answered it")
    func aCoverPickedAfterAClearGoesAfterIt() async throws {
        let write = PendingWrite.droppedCover.call
        try await Self.withOwedClear(
            .pane,
            pictureBytes: BoardArtwork.gradient(named: "Import pane cover"),
            offering: Self.offerCoversOverPendingWrites
        ) { run in
            let picker = try await ImportPaneFixture.openPicker(in: run)
            try run.press(
                run.listedControl(
                    named: ImportPaneFixture.back.name,
                    in: picker
                )
            )
            let use = try await run.layerControl(
                named: "Use as cover",
                "the picker's Use as cover"
            )
            try run.press(use)
            try await run.settled()
            #expect(run.calls(write).isEmpty)
            let over = try await run.overBudget(
                .importPane(.writePickedCoverAfterClear),
                settling: "the picker to close on the new cover",
                until: { run.window.attachedSheet == nil }
            ) {
                #expect(
                    run.app.line.handOnHeld(
                        call: PendingWrite.clearMetadata.call
                    )
                )
            }
            try await run.settled()
            #expect(
                run.calls(write) == [
                    "\(ImportPaneFixture.encodedKey), \(ImportPaneFixture.back.selection)"
                ]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A cover is sent when core refuses the Clear metadata before it")
    func aCoverGoesWhenCoreRefusesTheClearBeforeIt() async throws {
        let drop = PendingWrite.droppedCover
        let refusal = try #require(
            DisplayError(ImportPaneFixture.titleRefusal)
        )
        try await Self.withOwedClear(
            .pane,
            offering: Self.refuseClear
        ) { run in
            try await drop.press(in: run)
            try await run.settled()
            #expect(run.calls(drop.call).isEmpty)
            let over = try await run.overBudget(
                .importPane(.writeCoverAfterRefusedClear),
                settling: "the cover to be sent and the refusal to show",
                until: {
                    run.calls(drop.call).count == 1
                        && run.window.attachedSheet != nil
                }
            ) {
                #expect(
                    run.app.line.handOnHeld(
                        call: PendingWrite.clearMetadata.call
                    )
                )
            }
            try await run.settled()
            try await run.closeAlert(saying: refusal.line)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Picks *Clear metadata* at `place`, then runs `body` with core's answer
    /// to it held. `offer` changes what the fake core offers and answers, and
    /// `pictureBytes` are its pictures.
    private static func withOwedClear(
        _ place: ClearPlace,
        pictureBytes: Data? = nil,
        offering offer: (FakeImport) -> Void = { _ in },
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await ImportPaneFixture.openInMainWindow(
            candidate: PendingWrite.droppedCover.candidate,
            pictureBytes: pictureBytes
        ) { fake in
            ImportPaneFixture.answerPendingWrites(on: fake, refusing: false)
            offeringClear(refusingCovers: false)(fake)
            offer(fake)
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: place.call)
                try await place.clear(in: run)
                try await run.settled("Clear metadata to be sent") {
                    run.calls(place.call).count == 1
                }
                try await body(run)
            }
        }
    }

    /// The folder's pictures for the *Change cover* sheet, with the pane's
    /// writes answered.
    private static func offerCoversOverPendingWrites(on fake: FakeImport) {
        ImportPaneFixture.offerCovers(in: fake)
        ImportPaneFixture.answerPendingWrites(on: fake, refusing: false)
    }

    /// Core refuses each *Clear metadata* and takes each other write.
    private static func refuseClear(on fake: FakeImport) {
        fake.candidates.write.change {
            $0 = { command, candidate in
                if case .clearMetadata = command {
                    throw ImportPaneFixture.titleRefusal
                }
                return candidate
            }
        }
    }

    /// Core's answers for a folder whose row offers *Clear metadata*, which
    /// core runs. When `refusingCovers`, core refuses each cover.
    private static func offeringClear(
        refusingCovers: Bool
    ) -> (FakeImport) -> Void {
        { fake in
            if refusingCovers { refuseCovers(on: fake) }
            offer(.clearMetadata, in: fake)
            fake.list.selectionAction.change { $0 = { _, _, _ in [] } }
        }
    }
}
