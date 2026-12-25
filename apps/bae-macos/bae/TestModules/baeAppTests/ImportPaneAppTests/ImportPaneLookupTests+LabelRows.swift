import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The pane's label rows: what typing, adding and removing send, core's
/// refusals included. Spec §3.6.
extension ImportPaneLookupTests {
    private nonisolated static let labelRefusal = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "The label cannot be stored."
    )

    private static var labelRefusalLine: String {
        get throws { try #require(DisplayError(labelRefusal)).line }
    }

    @Test("Import stores a refused label name and the catalog number typed")
    func anImportStoresEachTextOfALabelRow() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1")
        ]
        try await Self.withRefusedLabelName(labels) { run in
            try await Self.type(
                "CAT-NEW",
                over: "CAT-1",
                of: "Catalog number",
                in: run
            )
            let start = try run.control("Import")
            let over = try await run.overBudget(
                .importPane(.importOverTypedLabel),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                try HostedInput.click(start, in: run.window)
            }
            #expect(try Self.field("Label", shows: "Label New", in: run))
            #expect(try Self.field("Catalog number", shows: "CAT-NEW", in: run))
            // Import sends the focused number, and the refused name again,
            // in either order.
            let sent: [BridgeLabelChange] = [
                .catalogNumber(id: labels[0].id, catalogNumber: "CAT-NEW"),
                .name(id: labels[0].id, name: "Label New"),
            ]
            let calls = run.calls("import.changeCandidateLabels").suffix(2)
            #expect(
                sent.allSatisfy { change in
                    calls.contains { $0.hasSuffix("\([change])") }
                },
                "\(calls)"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Removing a label with refused text leaves the next label its own")
    func removingALabelTakesItsRefusedText() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1"),
            BridgeRawLabelEdit(name: "Label Two", catalogNumber: "CAT-2"),
        ]
        try await Self.withRefusedLabelName(labels) { run in
            let remove = try run.control("Remove Label One")
            let over = try await run.overBudget(
                .importPane(.removeLabelWithRefusedText),
                settling: "the removal to be asked for",
                until: { run.calls("import.changeCandidateLabels").count == 2 }
            ) {
                try HostedInput.click(remove, in: run.window)
            }
            #expect(try Self.field("Label", shows: "Label Two", in: run))
            #expect(try Self.field("Catalog number", shows: "CAT-2", in: run))
            #expect(try !Self.field("Label", shows: "Label New", in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            // Nothing of the removed row is left for Import to send.
            try HostedInput.click(try run.control("Import"), in: run.window)
            try await run.settled("the import to be asked for") {
                run.calls("import.startImport").count == 1
            }
            #expect(run.calls("import.changeCandidateLabels").count == 2)
        }
    }

    @Test("Removing a label while the next one's name is typed removes it")
    func removingALabelDuringAPauseKeepsItRemoved() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1"),
            BridgeRawLabelEdit(name: "Label Two", catalogNumber: "CAT-2"),
        ]
        let clock = ManualClock()
        try await ImportPaneFixture.openInMainWindow(debounceClock: clock) {
            fake in
            Self.storeLabels(labels, on: fake)
        } _: { run in
            try await run.withKeyFocus {
                try await Self.type(
                    "Label New",
                    over: "Label Two",
                    of: "Label",
                    in: run
                )
                let remove = try run.control("Remove Label One")
                let over = try await run.overBudget(
                    .importPane(.removeLabelDuringAPause),
                    settling: "the typed name to be sent after the removal",
                    until: {
                        run.calls("import.changeCandidateLabels").count == 2
                    }
                ) {
                    try HostedInput.click(remove, in: run.window)
                    try await run.settled("the removal to be asked for") {
                        run.calls("import.changeCandidateLabels").count == 1
                    }
                    clock.advance(by: CommittedTextField.commitDelay)
                }
                #expect(try Self.field("Label", shows: "Label New", in: run))
                #expect(try !Self.field("Label", shows: "Label One", in: run))
                // The removal left the row first, and the name names it still.
                let sent = [
                    BridgeLabelChange.name(id: labels[1].id, name: "Label New")
                ]
                #expect(
                    run.calls("import.changeCandidateLabels").last?
                        .hasSuffix("\(sent)") == true
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A label whose removal core refused keeps its own text")
    func aRefusedRemovalLeavesEachRowItsText() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1"),
            BridgeRawLabelEdit(name: "Label Two", catalogNumber: "CAT-2"),
        ]
        try await Self.withRefusedLabelName(labels, refusals: 2) { run in
            let remove = try run.control("Remove Label One")
            let over = try await run.overBudget(
                .importPane(.removeRefusedLabel),
                settling: "the refusal to show",
                until: { run.window.attachedSheet != nil }
            ) {
                try HostedInput.click(remove, in: run.window)
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            try await run.closeAlert(saying: Self.labelRefusalLine)
            // Another write to the draft removes the second label.
            try Self.deliverLabels([labels[0]], in: run)
            try await run.settled("the second label to leave") {
                try !Self.field("Catalog number", shows: "CAT-2", in: run)
            }
            #expect(try Self.field("Label", shows: "Label New", in: run))
            #expect(try Self.field("Catalog number", shows: "CAT-1", in: run))
        }
    }

    @Test("A name typed while a refused removal is unanswered keeps both rows")
    func aNameSentAfterARefusedRemovalKeepsBothRows() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1"),
            BridgeRawLabelEdit(name: "Label Two", catalogNumber: "CAT-2"),
        ]
        try await Self.withRefusedLabelName(labels, refusals: 2) { run in
            run.app.line.hold(call: "import.changeCandidateLabels")
            let remove = try run.control("Remove Label One")
            let over = try await run.overBudget(
                .importPane(.typeDuringRefusedRemoval),
                settling: "the typed name to be stored",
                until: { run.calls("import.changeCandidateLabels").count == 3 }
            ) {
                try HostedInput.click(remove, in: run.window)
                try await run.settled("the removal to be asked for") {
                    run.calls("import.changeCandidateLabels").count == 2
                }
                try await Self.type(
                    "Label Newer",
                    over: "Label Two",
                    of: "Label",
                    in: run
                )
                try HostedInput.click(
                    try run.control("Album title", as: .textField),
                    in: run.window
                )
                try await run.settled()
                try await Self.refuseHeldRemoval(in: run)
            }
            #expect(
                run.app.line.handOnHeld(call: "import.changeCandidateLabels")
            )
            try await run.settled()
            let sent = [
                BridgeLabelChange.name(id: labels[1].id, name: "Label Newer")
            ]
            #expect(
                run.calls("import.changeCandidateLabels").last?
                    .hasSuffix("\(sent)") == true
            )
            #expect(try Self.field("Label", shows: "Label New", in: run))
            #expect(try Self.field("Label", shows: "Label Newer", in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A second removal leaves the label whose removal core refused")
    func aSecondRemovalKeepsARefusedOne() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1"),
            BridgeRawLabelEdit(name: "Label Two", catalogNumber: "CAT-2"),
        ]
        try await Self.openWithKeyFocus(labels, refusing: 1) { run in
            run.app.line.hold(call: "import.changeCandidateLabels")
            let over = try await run.overBudget(
                .importPane(.removeDuringRefusedRemoval),
                settling: "the second removal to be asked for",
                until: { run.calls("import.changeCandidateLabels").count == 2 }
            ) {
                try await Self.removeBoth(in: run)
                try await Self.refuseHeldRemoval(in: run)
            }
            #expect(
                run.app.line.handOnHeld(call: "import.changeCandidateLabels")
            )
            try await run.settled("the second label to leave") {
                try !Self.field("Catalog number", shows: "CAT-2", in: run)
            }
            #expect(
                run.calls("import.changeCandidateLabels").last?
                    .hasSuffix("\([Self.removal(of: labels[1])])")
                    == true
            )
            #expect(try Self.field("Label", shows: "Label One", in: run))
            #expect(try Self.field("Catalog number", shows: "CAT-1", in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Import waits for a removal that waits for the one before it")
    func anImportWaitsForAWaitingRemoval() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1"),
            BridgeRawLabelEdit(name: "Label Two", catalogNumber: "CAT-2"),
        ]
        try await Self.openWithKeyFocus(labels) { run in
            run.app.line.hold(call: "import.changeCandidateLabels")
            let over = try await run.overBudget(
                .importPane(.importDuringRemovals),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                try await Self.removeBoth(in: run)
                try HostedInput.click(
                    try run.control("Import"),
                    in: run.window
                )
                try await run.settled()
                #expect(run.calls("import.startImport").isEmpty)
                #expect(
                    run.app.line.handOnHeld(
                        call: "import.changeCandidateLabels"
                    )
                )
                try await run.settled("the second removal to be asked for") {
                    run.calls("import.changeCandidateLabels").count == 2
                }
                #expect(run.calls("import.startImport").isEmpty)
                #expect(
                    run.app.line.handOnHeld(
                        call: "import.changeCandidateLabels"
                    )
                )
            }
            #expect(
                run.calls("import.changeCandidateLabels").last?
                    .hasSuffix("\([Self.removal(of: labels[1])])")
                    == true
            )
            #expect(try !Self.field("Catalog number", shows: "CAT-1", in: run))
            #expect(try !Self.field("Catalog number", shows: "CAT-2", in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Import does not run after core refuses a removal it waited for")
    func anImportStopsAtARefusedRemoval() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1")
        ]
        try await Self.openWithKeyFocus(labels, refusing: 1) { run in
            run.app.line.hold(call: "import.changeCandidateLabels")
            let over = try await run.overBudget(
                .importPane(.importDuringRefusedRemoval),
                settling: "the refusal to show",
                until: { run.window.attachedSheet != nil }
            ) {
                try HostedInput.click(
                    try run.control("Remove Label One"),
                    in: run.window
                )
                try await run.settled("the removal to be asked for") {
                    run.calls("import.changeCandidateLabels").count == 1
                }
                try HostedInput.click(
                    try run.control("Import"),
                    in: run.window
                )
                try await run.settled()
                #expect(
                    run.app.line.handOnHeld(
                        call: "import.changeCandidateLabels"
                    )
                )
            }
            try await run.closeAlert(saying: Self.labelRefusalLine)
            #expect(run.calls("import.startImport").isEmpty)
            #expect(try Self.field("Catalog number", shows: "CAT-1", in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A second Add label before core answers adds a second row")
    func aSecondAddKeepsTheFirstAddedRow() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1")
        ]
        try await Self.openWithKeyFocus(labels) { run in
            run.app.line.hold(call: "import.changeCandidateLabels")
            let over = try await run.overBudget(
                .importPane(.addLabelTwice),
                settling: "the second row to be asked for",
                until: { run.calls("import.changeCandidateLabels").count == 2 }
            ) {
                try await Self.addTwice(in: run)
                #expect(
                    run.app.line.handOnHeld(
                        call: "import.changeCandidateLabels"
                    )
                )
            }
            #expect(
                run.app.line.handOnHeld(call: "import.changeCandidateLabels")
            )
            try await run.settled()
            #expect(
                run.calls("import.changeCandidateLabels").last?
                    .hasSuffix("\([BridgeLabelChange.add])") == true
            )
            #expect(try Self.labelFieldCount(in: run) == 3)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A waiting add leaves out the label another write removed")
    func aWaitingAddKeepsAnotherWritesRemoval() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1"),
            BridgeRawLabelEdit(name: "Label Two", catalogNumber: "CAT-2"),
            BridgeRawLabelEdit(name: "Label Three", catalogNumber: "CAT-3"),
        ]
        try await Self.openWithKeyFocus(labels) { run in
            run.app.line.hold(call: "import.changeCandidateLabels")
            let over = try await run.overBudget(
                .importPane(.addLabelsOverAnotherRemoval),
                settling: "the second row to be asked for",
                until: { run.calls("import.changeCandidateLabels").count == 2 }
            ) {
                try await Self.addTwice(in: run)
                // Another write to the draft removes the second label.
                try Self.deliverLabels([labels[0], labels[2]], in: run)
                try await run.settled("the second label to leave") {
                    try !Self.field("Catalog number", shows: "CAT-2", in: run)
                }
                #expect(
                    run.app.line.handOnHeld(
                        call: "import.changeCandidateLabels"
                    )
                )
            }
            #expect(
                run.app.line.handOnHeld(call: "import.changeCandidateLabels")
            )
            try await run.settled()
            #expect(
                run.calls("import.changeCandidateLabels").last?
                    .hasSuffix("\([BridgeLabelChange.add])") == true
            )
            #expect(try Self.field("Catalog number", shows: "CAT-3", in: run))
            #expect(try !Self.field("Catalog number", shows: "CAT-2", in: run))
            #expect(try Self.labelFieldCount(in: run) == 4)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A label added while a write waits joins the labels another left")
    func anAddedLabelJoinsTheLabelsAnotherWriteLeft() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1")
        ]
        let picked = BridgeRawLabelEdit(
            name: "Label Picked",
            catalogNumber: "CAT-9"
        )
        try await Self.openWithKeyFocus(labels) { run in
            try await ImportPaneFixture.typeAlbumTitle(
                "Edited Album Title",
                in: run
            )
            run.app.line.hold(call: "import.setCandidateEditField")
            try run.key(.return)
            try await run.settled("the title to be sent") {
                run.calls("import.setCandidateEditField").count == 1
            }
            let over = try await run.overBudget(
                .importPane(.addLabelOverAnotherWrite),
                settling: "the added label to be stored",
                until: { (try? Self.labelFieldCount(in: run)) == 2 }
            ) {
                try HostedInput.click(
                    try run.control("Add label"),
                    in: run.window
                )
                // Another write to the draft replaces the labels, as a pick
                // from Find online does.
                try Self.deliverLabels([picked], in: run)
                try await run.settled("the other label to show") {
                    try Self.field("Label", shows: "Label Picked", in: run)
                }
                #expect(
                    run.app.line.handOnHeld(
                        call: "import.setCandidateEditField"
                    )
                )
            }
            try await run.settled()
            #expect(
                run.calls("import.changeCandidateLabels")
                    .map {
                        $0.hasSuffix("\([BridgeLabelChange.add])")
                    } == [true]
            )
            #expect(try Self.field("Label", shows: "Label Picked", in: run))
            #expect(try !Self.field("Label", shows: "Label One", in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Import does not run when the label being typed in was removed")
    func anImportStopsAtTextOfARemovedLabel() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1"),
            BridgeRawLabelEdit(name: "Label Two", catalogNumber: "CAT-2"),
        ]
        try await Self.openWithKeyFocus(labels) { run in
            run.app.line.hold(call: "import.changeCandidateLabels")
            let over = try await run.overBudget(
                .importPane(.importOverTextOfARemovedLabel),
                settling: "the removed label to leave",
                until: {
                    (try? Self.field("Label", shows: "", in: run)) == true
                }
            ) {
                try HostedInput.click(
                    try run.control("Add label"),
                    in: run.window
                )
                try await run.settled("the row to be asked for") {
                    run.calls("import.changeCandidateLabels").count == 1
                }
                try await Self.type(
                    "Label New",
                    over: "Label Two",
                    of: "Label",
                    in: run
                )
                try HostedInput.click(
                    try run.control("Import"),
                    in: run.window
                )
                try await run.settled()
                // Another write to the draft removes the label typed into.
                try Self.deliverLabels([labels[0]], in: run)
                try await run.settled("the removed label to leave") {
                    try !Self.field("Catalog number", shows: "CAT-2", in: run)
                }
                #expect(
                    run.app.line.handOnHeld(
                        call: "import.changeCandidateLabels"
                    )
                )
                try await run.settled("the typed name to be sent") {
                    run.calls("import.changeCandidateLabels").count == 2
                }
                #expect(
                    run.app.line.handOnHeld(
                        call: "import.changeCandidateLabels"
                    )
                )
                try await run.settled("the reason to show") {
                    run.window.attachedSheet != nil
                }
            }
            let alert = try #require(run.window.attachedSheet)
            #expect(try run.alertWords(in: alert).contains(Self.rowGone))
            try await run.closeAlert(saying: Self.rowGone)
            #expect(run.calls("import.startImport").isEmpty)
            #expect(try !Self.field("Label", shows: "Label New", in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The text of a label removed while it is typed is refused")
    func theTextBeingTypedInARemovedLabelIsRefused() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1"),
            BridgeRawLabelEdit(name: "Label Two", catalogNumber: "CAT-2"),
        ]
        let clock = ManualClock()
        try await ImportPaneFixture.openInMainWindow(debounceClock: clock) {
            fake in
            Self.storeLabels(labels, on: fake)
        } _: { run in
            try await run.withKeyFocus {
                try await Self.type(
                    "Label New",
                    over: "Label Two",
                    of: "Label",
                    in: run
                )
                let over = try await run.overBudget(
                    .importPane(.removeTheTypedLabel),
                    settling: "the reason to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    // Another write to the draft removes the label typed into.
                    try Self.deliverLabels([labels[0]], in: run)
                    try await run.settled("the removed label to leave") {
                        try !Self.field(
                            "Catalog number",
                            shows: "CAT-2",
                            in: run
                        )
                    }
                    // The pause that ends the typing sends the text.
                    clock.advance(by: CommittedTextField.commitDelay)
                }
                let alert = try #require(run.window.attachedSheet)
                #expect(try run.alertWords(in: alert).contains(Self.rowGone))
                try await run.closeAlert(saying: Self.rowGone)
                let named = BridgeLabelChange.name(
                    id: labels[1].id,
                    name: "Label New"
                )
                #expect(
                    run.calls("import.changeCandidateLabels")
                        .map {
                            $0.hasSuffix("\([named])")
                        } == [true]
                )
                #expect(try !Self.field("Label", shows: "Label New", in: run))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// What the alert says when core refuses text typed in a label row that
    /// is gone.
    private static let rowGone =
        "Could not save that change: That row no longer exists, so bae did not save your text."

    @Test("A typed name stays with its label when another one is removed")
    func aTypedNameStaysWithItsLabel() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1"),
            BridgeRawLabelEdit(name: "Label Two", catalogNumber: "CAT-2"),
            BridgeRawLabelEdit(name: "Label Three", catalogNumber: "CAT-3"),
        ]
        try await Self.openWithKeyFocus(labels) { run in
            try await Self.type(
                "Label New",
                over: "Label Three",
                of: "Label",
                in: run
            )
            let over = try await run.overBudget(
                .importPane(.removeLabelAboveATypedOne),
                settling: "the typed name to be sent",
                until: { run.calls("import.changeCandidateLabels").count == 1 }
            ) {
                // Another write to the draft removes the second label.
                try Self.deliverLabels([labels[0], labels[2]], in: run)
                try await run.settled("the second label to leave") {
                    try !Self.field("Catalog number", shows: "CAT-2", in: run)
                }
                try HostedInput.click(
                    try run.control("Album title", as: .textField),
                    in: run.window
                )
            }
            let named = BridgeLabelChange.name(
                id: labels[2].id,
                name: "Label New"
            )
            #expect(
                run.calls("import.changeCandidateLabels").last?
                    .hasSuffix("\([named])") == true
            )
            #expect(try Self.field("Label", shows: "Label New", in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Import runs after the person removes the label they typed in")
    func anImportRunsAfterRemovingTheTypedLabel() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1"),
            BridgeRawLabelEdit(name: "Label Two", catalogNumber: "CAT-2"),
        ]
        try await Self.openWithKeyFocus(labels) { run in
            run.app.line.hold(call: "import.changeCandidateLabels")
            try await Self.type(
                "Label New",
                over: "Label One",
                of: "Label",
                in: run
            )
            let over = try await run.overBudget(
                .importPane(.importAfterRemovingATypedLabel),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                try HostedInput.click(
                    try run.control("Remove Label One"),
                    in: run.window
                )
                // The row's typed text goes to core before the removal.
                try await run.settled("the typed name to be sent") {
                    run.calls("import.changeCandidateLabels").count == 1
                }
                try HostedInput.click(
                    try run.control("Import"),
                    in: run.window
                )
                try await run.settled()
                #expect(
                    run.app.line.handOnHeld(
                        call: "import.changeCandidateLabels"
                    )
                )
                try await run.settled("the removal to be asked for") {
                    run.calls("import.changeCandidateLabels").count == 2
                }
                #expect(
                    run.app.line.handOnHeld(
                        call: "import.changeCandidateLabels"
                    )
                )
            }
            let named = BridgeLabelChange.name(
                id: labels[0].id,
                name: "Label New"
            )
            let sent = [named, Self.removal(of: labels[0])]
            #expect(
                zip(run.calls("import.changeCandidateLabels"), sent)
                    .allSatisfy { $0.hasSuffix("\([$1])") }
            )
            #expect(try !Self.field("Catalog number", shows: "CAT-1", in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Adds a label, then another while core has yet to answer the first.
    private static func addTwice(in run: HarnessWindow) async throws {
        try HostedInput.click(try run.control("Add label"), in: run.window)
        try await run.settled("the first row to be asked for") {
            run.calls("import.changeCandidateLabels").count == 1
        }
        try HostedInput.click(try run.control("Add label"), in: run.window)
        try await run.settled()
    }

    /// How many label name fields the pane shows.
    private static func labelFieldCount(in run: HarnessWindow) throws -> Int {
        try run.elements(of: .textField)
            .filter { run.names($0).contains("Label") }
            .count
    }

    /// Hands the pane a draft whose labels are `labels`, as a write the pane
    /// did not make would.
    private static func deliverLabels(
        _ labels: [BridgeRawLabelEdit],
        in run: HarnessWindow
    ) throws {
        let fake = run.app.handle.fakeImport
        var candidate = try #require(
            fake.candidates.candidates.value[ImportPaneFixture.key]
        )
        candidate.summary?.metadataDraft.pressing.labels =
            BridgeLabelRow.rows(labels)
        fake.candidates.deliver(candidate, for: ImportPaneFixture.key)
    }

    /// Opens the pane on a draft with `labels` in a window with the key focus,
    /// then runs `body`. Core refuses the first `refusals` changes.
    private static func openWithKeyFocus(
        _ labels: [BridgeRawLabelEdit],
        refusing refusals: Int = 0,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await ImportPaneFixture.openInMainWindow { fake in
            storeLabels(labels, on: fake, refusing: refusals)
        } _: { run in
            try await run.withKeyFocus { try await body(run) }
        }
    }

    /// Removes the first label, then the second while core has yet to answer
    /// the first removal.
    private static func removeBoth(in run: HarnessWindow) async throws {
        try HostedInput.click(
            try run.control("Remove Label One"),
            in: run.window
        )
        try await run.settled("the removal to be asked for") {
            run.calls("import.changeCandidateLabels").count == 1
        }
        try HostedInput.click(
            try run.control("Remove Label Two"),
            in: run.window
        )
        try await run.settled()
    }

    /// Hands on core's refusal of the held removal and closes its alert.
    private static func refuseHeldRemoval(
        in run: HarnessWindow
    ) async throws {
        #expect(run.app.line.handOnHeld(call: "import.changeCandidateLabels"))
        try await run.settled("the refusal to show") {
            run.window.attachedSheet != nil
        }
        try await run.closeAlert(saying: labelRefusalLine)
    }

    private static func removal(
        of label: BridgeRawLabelEdit
    ) -> BridgeLabelChange {
        .remove(id: label.id)
    }

    /// Core's answer to each change of the labels: it makes it.
    private static func storeLabels(
        _ labels: [BridgeRawLabelEdit],
        on fake: FakeImport,
        refusing refusals: Int = 0
    ) {
        fake.candidates.candidates.change {
            $0[ImportPaneFixture.key]?.summary?.metadataDraft.pressing
                .labels = BridgeLabelRow.rows(labels)
        }
        let refused = Recorded(0)
        fake.candidates.write.change {
            $0 = { command, candidate in
                var after = candidate
                switch command {
                case .changeLabels(let changes):
                    guard refused.value == refusals else {
                        refused.change { $0 += 1 }
                        throw labelRefusal
                    }
                    let summary = try #require(after.summary)
                    let rows = summary.metadataDraft.pressing.labels
                    after.summary?.metadataDraft.pressing.labels =
                        BridgeLabelRow.rows(
                            try bridgeLabelsAfter(
                                labels: rows.map(\.label),
                                changes: changes
                            )
                        )
                case .setEditField, .startImport:
                    break
                default:
                    throw ImportPaneFixture.unexpected(command)
                }
                return after
            }
        }
    }

    /// Opens the pane on a draft with `labels`, types "Label New" over the
    /// first label's name, leaves the field, and dismisses the alert that
    /// says core refused it, then runs `body`. Core refuses the first
    /// `refusals` changes and stores each later one.
    private static func withRefusedLabelName(
        _ labels: [BridgeRawLabelEdit],
        refusals: Int = 1,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await openWithKeyFocus(labels, refusing: refusals) { run in
            try await type("Label New", over: "Label One", of: "Label", in: run)
            // Another field takes the focus, which sends the name.
            try HostedInput.click(
                try run.control("Album title", as: .textField),
                in: run.window
            )
            try await run.settled("the refusal to show") {
                run.window.attachedSheet != nil
            }
            try await run.closeAlert(saying: labelRefusalLine)
            try await body(run)
        }
    }

    /// Types `text` over the field named `name` that shows `old`, which keeps
    /// the focus.
    static func type(
        _ text: String,
        over old: String,
        of name: String,
        in run: HarnessWindow
    ) async throws {
        let field = try #require(
            try run.elements(of: .textField)
                .first { node in
                    guard case .text(let value) = node.value else {
                        return false
                    }
                    return run.names(node).contains(name) && value == old
                },
            "no \(name) field shows \(old): \(run.shownWords())"
        )
        try await ImportPaneFixture.type(
            text,
            into: field,
            named: name,
            in: run
        )
    }
}
