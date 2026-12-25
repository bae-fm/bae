import AppKit
import BaeKit
import BaeKitStore
import BaeKitViews
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What the release editor shows of the release's pressing: its fields, the
/// search that finds it, and its pictures and files, whose changes go on after
/// the editor closes. ReleaseEditorAppTests has the cases of the album's and
/// the tracks' fields.
@MainActor
@Suite("Edit a library release's pressing", .serialized)
struct ReleaseEditorPressingInteractionTests {
    /// The rows `EditorFixture.opening` has.
    private static let labelA = BridgeRawLabelEdit(
        name: "Label A",
        catalogNumber: "AB 100"
    )
    private static let labelB = BridgeRawLabelEdit(
        name: "Label B",
        catalogNumber: "CL 719"
    )
    private static let barcode = BridgeRawBarcodeEdit(code: "000000000000")

    @Test("The medium stepper increases the existing carrier count")
    func increasesMediumCount() async throws {
        let count = BridgePressingFactEdit.mediumCount(
            mediaCount: .init(medium: .cd, count: 2)
        )
        var pressing = EditorFixture.opening.values.pressing
        pressing.facts.media = PreviewData.media(.cd, 2)
        try await EditorFixture.open(
            handle: EditorFixture.handle(
                change: EditorFixture.answering(count, with: pressing)
            )
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let stepper = try await run.layerElement("Number of CD")
            let root = stepper.window.sheetRoot
            var point = stepper.node.center(in: root)
            point.y += stepper.node.height / 4
            let local = stepper.window.convertPoint(
                fromScreen: root.convertPoint(toScreen: point)
            )
            let over = try await run.overBudget(
                .releaseEditor(.changeReleaseMediumCount)
            ) {
                try HostedInput.click(at: local, in: stepper.window)
            }
            #expect(run.calls("releaseEdit.withPressingFact") == ["\(count)"])
            #expect(try run.layerWords(in: stepper.window).contains("×2"))
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Remove CD leaves the pressing without a carrier")
    func removesMedium() async throws {
        let fact = BridgePressingFactEdit.mediumCount(
            mediaCount: .init(medium: .cd, count: 0)
        )
        var pressing = EditorFixture.opening.values.pressing
        pressing.facts.media = []
        pressing.mediaIsEmpty = true
        try await changesPressingRows(
            "Remove CD",
            as: .releaseEditor(.removeReleaseMedium),
            call: RecordedCall("releaseEdit.withPressingFact", "\(fact)"),
            shows: "Add medium",
            hides: "Remove CD",
            change: EditorFixture.answering(fact, with: pressing)
        )
    }

    @Test("Remove drops the Discogs detail")
    func removesDiscogsDetail() async throws {
        var opening = EditorFixture.opening
        opening.values.pressing.facts.discogsDetails = [.remastered]
        opening.values.pressing.discogsDetailsAreEmpty = false
        opening.pressingOffers.discogsDetails = [.lp]
        let label = bridgeDiscogsDetailLabel(detail: .remastered).text
        let fact = BridgePressingFactEdit.removeDiscogsDetail(
            detail: .remastered
        )
        var pressing = opening.values.pressing
        pressing.facts.discogsDetails = []
        pressing.discogsDetailsAreEmpty = true
        try await changesPressingRows(
            "Remove \(label)",
            as: .releaseEditor(.removeReleaseDiscogsDetail),
            call: RecordedCall("releaseEdit.withPressingFact", "\(fact)"),
            shows: "Add detail",
            hides: label,
            opening: opening,
            change: EditorFixture.answering(fact, with: pressing)
        )
    }

    @Test("Add label keeps the existing labels and opens a blank row")
    func addsReleaseLabel() async throws {
        let opening = EditorFixture.opening
        let added: [BridgeLabelChange] = [.add]
        try await changesPressingRows(
            "Add label",
            as: .releaseEditor(.addReleaseLabel),
            call: RecordedCall("releaseEdit.withLabelChanges", "\(added)"),
            shows: "Remove Label B",
            fields: ("Label", 3),
            opening: opening
        )
    }

    @Test("Removing a label keeps the other label")
    func removesReleaseLabel() async throws {
        let removed: [BridgeLabelChange] = [
            .remove(id: Self.labelB.id)
        ]
        try await changesPressingRows(
            "Remove Label B",
            as: .releaseEditor(.removeReleaseLabel),
            call: RecordedCall("releaseEdit.withLabelChanges", "\(removed)"),
            shows: "Remove Label A",
            hides: "Remove Label B",
            fields: ("Label", 1)
        )
    }

    @Test("Add barcode keeps the current barcode and opens a blank row")
    func addsReleaseBarcode() async throws {
        let added: [BridgeBarcodeChange] = [.add]
        try await changesPressingRows(
            "Add barcode",
            as: .releaseEditor(.addReleaseBarcode),
            call: RecordedCall("releaseEdit.withBarcodeChanges", "\(added)"),
            shows: "Remove 000000000000",
            fields: ("Barcode", 2)
        )
    }

    @Test("Removing the barcode leaves its Add control")
    func removesReleaseBarcode() async throws {
        let removed: [BridgeBarcodeChange] = [
            .remove(id: Self.barcode.id)
        ]
        try await changesPressingRows(
            "Remove 000000000000",
            as: .releaseEditor(.removeReleaseBarcode),
            call: RecordedCall(
                "releaseEdit.withBarcodeChanges",
                "\(removed)"
            ),
            shows: "Add barcode",
            hides: "Remove 000000000000",
            fields: ("Barcode", 0)
        )
    }
}

extension ReleaseEditorPressingInteractionTests {
    @Test(
        "After a refused removal, the text typed in a label's row goes to that label"
    )
    func aFailedRemovalKeepsTypedTextWithItsEntry() async throws {
        let (handle, third) = try Self.refusingTheFirstOfThreeLabelChanges()
        try await EditorFixture.open(
            handle: handle,
            debounceClock: ManualClock()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            let removeFirst = try await run.layerElement("Remove Label A")
            let over = try await run.overBudget(
                .releaseEditor(.typeInALabelAfterARefusedRemoval),
                settling: "the typed name to reach the form",
                until: {
                    run.calls("releaseEdit.withLabelChanges").count == 3
                }
            ) {
                try run.press(removeFirst)
                try await run.settled("the removal to be refused") {
                    run.calls("releaseEdit.withLabelChanges").count == 1
                }
                try EditorFixture.type(
                    "Label X",
                    into: try run.textField(showing: "Label B", in: sheet),
                    in: run
                )
                // The refusal's notice moved the rows.
                try run.press(try await run.layerElement("Remove Label C"))
                try await run.settled("the last label to leave") {
                    run.calls("releaseEdit.withLabelChanges").count == 2
                }
                try HostedInput.keyDown(.return, in: sheet)
            }
            let first: [BridgeLabelChange] = [.remove(id: Self.labelA.id)]
            let last: [BridgeLabelChange] = [.remove(id: third)]
            let typed: [BridgeLabelChange] = [
                .name(id: Self.labelB.id, name: "Label X")
            ]
            #expect(
                run.calls("releaseEdit.withLabelChanges")
                    == ["\(first)", "\(last)", "\(typed)"]
            )
            #expect(
                try run.layerWords(in: sheet).contains("Remove Label A"),
                "the refused removal dropped its row"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "A screen reader reads the pressing's controls as one group, in the board's order"
    )
    func theControlsAreOneGroupInTheBoardsOrder() async throws {
        try await EditorFixture.open(handle: EditorFixture.handle()) { run in
            try await EditorFixture.openEditor(in: run)
            let control = try await run.layerElement("Remove CD")
            // The whole tree: a sheet's part of it keeps the parent indexes
            // of the whole.
            let nodes =
                try AccessibilityTree.read(
                    of: control.window.sheetRoot,
                    subject: "the pressing's controls"
                )
                .nodes
            // Each element comes after the one that holds it, so the last
            // group that holds both ends of the list is the innermost.
            let group = try #require(
                nodes.indices.last { index in
                    let held =
                        AccessibilityTree.nodes(
                            under: index,
                            in: nodes
                        )
                        .flatMap(run.names)
                    return nodes[index].role == kAXGroupRole
                        && held.contains("Year")
                        && held.contains("Add detail")
                },
                "no group holds the pressing's controls"
            )
            let unnamed: Set = [kAXStaticTextRole, kAXGroupRole, kAXImageRole]
            let named = AccessibilityTree.nodes(under: group, in: nodes)
                .filter { !unnamed.contains($0.role) }
                .compactMap { run.names($0).first }
            #expect(
                named == [
                    "Year",
                    "Number of CD",
                    "Remove CD",
                    "Add medium",
                    "Label",
                    "Catalog number",
                    "Remove Label A",
                    "Label",
                    "Catalog number",
                    "Remove Label B",
                    "Add label",
                    "Country",
                    "Barcode",
                    "Remove 000000000000",
                    "Add barcode",
                    "Status",
                    "Packaging",
                    "Add detail",
                ]
            )
        }
    }

    /// An editor over three labels whose first change of them is refused,
    /// and the id of the third.
    private static func refusingTheFirstOfThreeLabelChanges() throws -> (
        handle: FakeAppHandle, third: String
    ) {
        var opening = EditorFixture.opening
        try opening.values.pressing.apply([BridgeLabelChange.add])
        let third = try #require(opening.values.pressing.labels.last).label.id
        try opening.values.pressing.apply([
            BridgeLabelChange.name(id: third, name: "Label C")
        ])
        let refused = Recorded(false)
        let handle = EditorFixture.handle(
            opening: opening,
            change: { before, edit in
                if case .labels = edit, !refused.value {
                    refused.change { $0 = true }
                    throw BridgeError.Diagnostic(
                        category: .databaseBusy,
                        detail: "The label cannot be removed."
                    )
                }
                return try EditorFixture.change(before, edit)
            }
        )
        return (handle, third)
    }
}

extension ReleaseEditorPressingInteractionTests {

    @Test("Choosing a country updates the pressing's release area")
    func changesReleaseCountry() async throws {
        let area = BridgeReleaseArea.country(code: "JP")
        var pressing = EditorFixture.opening.values.pressing
        pressing.facts.area = area
        try await choosesPressingFact(
            .area(area: area),
            answering: pressing,
            from: "Country",
            choosing: area.text(reportingTo: RecordingBugReporter()),
            as: .releaseEditor(.setReleaseCountry)
        )
    }

    @Test("Choosing packaging updates the pressing's packaging")
    func changesReleasePackaging() async throws {
        let label = localizedCoreString(bridgePackagingKey(packaging: .digipak))
        var pressing = EditorFixture.opening.values.pressing
        pressing.facts.packaging = .digipak
        try await choosesPressingFact(
            .packaging(packaging: .digipak),
            answering: pressing,
            from: "Packaging",
            choosing: label,
            as: .releaseEditor(.setReleasePackaging)
        )
    }

    @Test("Choosing Official shows the pressing's new status")
    func choosesReleaseStatus() async throws {
        var pressing = EditorFixture.opening.values.pressing
        pressing.facts.status = .official
        try await choosesPressingFact(
            .status(status: .official),
            answering: pressing,
            from: "Status",
            choosing: localizedCoreString(
                bridgeReleaseStatusKey(status: .official)
            ),
            as: .releaseEditor(.setReleaseStatus)
        )
    }

    @Test("Add medium adds the chosen carrier with a count of one")
    func addsMedium() async throws {
        var pressing = EditorFixture.opening.values.pressing
        pressing.facts.media.append(EditorFixture.addedMedium)
        try await addsPressingFact(
            .mediumCount(mediaCount: EditorFixture.addedMedium),
            answering: pressing,
            from: "Add medium",
            choosing: bridgeMediumLabel(medium: .cassette).text,
            as: .releaseEditor(.addReleaseMedium)
        )
    }

    @Test("Add detail shows the chosen Discogs detail")
    func addsDiscogsDetail() async throws {
        var pressing = EditorFixture.opening.values.pressing
        pressing.facts.discogsDetails.append(.remastered)
        pressing.discogsDetailsAreEmpty = false
        try await addsPressingFact(
            .addDiscogsDetail(detail: .remastered),
            answering: pressing,
            from: "Add detail",
            choosing: bridgeDiscogsDetailLabel(detail: .remastered).text,
            as: .releaseEditor(.addReleaseDiscogsDetail)
        )
    }

    private func addsPressingFact(
        _ fact: BridgePressingFactEdit,
        answering pressing: BridgeRawPressingEdit,
        from name: String,
        choosing label: String,
        as interaction: Interaction
    ) async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle(
                change: EditorFixture.answering(fact, with: pressing)
            )
        ) { run in
            try await EditorFixture.openEditor(in: run)
            try run.press(try await run.layerElement(name))
            let choice = try await menuLine(label, in: run)
            let over = try await run.overBudget(interaction) {
                #expect(choice.accessibilityPerformPress())
            }
            let sheet = try #require(run.window.attachedSheet)
            #expect(try run.layerWords(in: sheet).contains("Remove \(label)"))
            #expect(run.calls("releaseEdit.withPressingFact") == ["\(fact)"])
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Committing a label preserves the other pressing fields")
    func commitsReleaseLabel() async throws {
        let name = "New Imprint"
        let typed: [BridgeLabelChange] = [
            .name(id: Self.labelA.id, name: name)
        ]
        try await commitsPressingText(
            name,
            replacing: "Label A",
            with: RecordedCall("releaseEdit.withLabelChanges", "\(typed)"),
            as: .releaseEditor(.editReleaseLabel)
        )
    }

    @Test("Return commits the pressing barcode")
    func commitsReleaseBarcode() async throws {
        let barcode = "001234567890"
        let typed: [BridgeBarcodeChange] = [
            .code(id: Self.barcode.id, code: barcode)
        ]
        try await commitsPressingText(
            barcode,
            replacing: "000000000000",
            with: RecordedCall("releaseEdit.withBarcodeChanges", "\(typed)"),
            as: .releaseEditor(.editReleaseBarcode)
        )
    }

    @Test("Text typed in a label row that is gone is refused")
    func refusesTextOfAGoneLabel() async throws {
        // The form that takes the text no longer has the label typed into.
        let typedInto = Self.labelA.id
        let handle = EditorFixture.handle(change: { before, edit in
            var after = before
            after.values.pressing.labels.removeAll { $0.label.id == typedInto }
            return try EditorFixture.change(after, edit)
        })
        try await EditorFixture.open(
            handle: handle,
            debounceClock: ManualClock()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            try EditorFixture.type(
                "New Imprint",
                into: try run.textField(showing: "Label A", in: sheet),
                in: run
            )
            let over = try await run.overBudget(
                .releaseEditor(.refuseGoneReleaseLabel)
            ) {
                try HostedInput.keyDown(.return, in: sheet)
            }
            #expect(
                try run.layerWords(in: sheet)
                    .contains {
                        $0.contains(
                            "That row no longer exists, so bae did not save your text."
                        )
                    }
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    private func choosesPressingFact(
        _ fact: BridgePressingFactEdit,
        answering pressing: BridgeRawPressingEdit,
        from name: String,
        choosing label: String,
        as interaction: Interaction
    ) async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle(
                change: EditorFixture.answering(fact, with: pressing)
            )
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            let nodes = try AccessibilityTree.layerNodes(in: sheet)
            let node = try #require(
                nodes.first {
                    $0.role != "AXStaticText" && run.names($0).contains(name)
                }
            )
            try run.press(LayerControl(window: sheet, node: node))
            let choice = try await menuLine(label, in: run)
            let over = try await run.overBudget(interaction) {
                #expect(choice.accessibilityPerformPress())
            }
            #expect(run.calls("releaseEdit.withPressingFact") == ["\(fact)"])
            #expect(
                try hasField(named: name, value: label, in: sheet, run: run)
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    private func commitsPressingText(
        _ value: String,
        replacing old: String,
        with call: RecordedCall,
        as interaction: Interaction
    ) async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle(),
            debounceClock: ManualClock()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            try EditorFixture.type(
                value,
                into: try run.textField(showing: old, in: sheet),
                in: run
            )
            let over = try await run.overBudget(interaction) {
                try HostedInput.keyDown(.return, in: sheet)
            }
            #expect(run.calls(call.name) == [call.arguments])
            #expect(
                try AccessibilityTree.layerNodes(in: sheet)
                    .contains { hasValue(value, in: $0) }
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    private func hasValue(_ value: String, in node: AccessibilityTree.Node)
        -> Bool
    {
        guard case .text(let text) = node.value else { return false }
        return text == value
    }

    private func changesPressingRows(
        _ button: String,
        as interaction: Interaction,
        call: RecordedCall,
        shows: String,
        hides: String? = nil,
        fields: (name: String, count: Int)? = nil,
        opening: FakeReleaseEditSnapshot = EditorFixture.opening,
        change: @escaping FakeReleaseEditForm.Change = EditorFixture.change
    ) async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle(opening: opening, change: change)
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let control = try await run.layerElement(button)
            let over = try await run.overBudget(interaction) {
                try run.press(control)
            }
            let words = try run.layerWords(in: control.window)
            #expect(words.contains(shows))
            if let hides { #expect(!words.contains(hides)) }
            if let fields {
                let nodes = try AccessibilityTree.layerNodes(in: control.window)
                let matching = nodes.filter {
                    $0.role == "AXTextField"
                        && run.names($0).contains(fields.name)
                }
                #expect(matching.count == fields.count)
            }
            #expect(run.calls(call.name) == [call.arguments])
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
