import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import Testing

@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension ReleaseEditorInteractionTests {
    @Test("The medium stepper increases the existing carrier count")
    func increasesMediumCount() async throws {
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle()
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
            let count = BridgePressingFactEdit.mediumCount(
                mediaCount: .init(medium: .cd, count: 2)
            )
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
        try await changesPressingRows(
            "Remove CD",
            as: .releaseEditor(.removeReleaseMedium),
            call: RecordedCall("releaseEdit.withPressingFact", "\(fact)"),
            shows: "Add medium",
            hides: "Remove CD"
        )
    }

    @Test("Remove drops the Discogs detail")
    func removesDiscogsDetail() async throws {
        var opening = EditorFixture.opening()
        opening.values.pressing.facts.discogsDetails = [.remastered]
        opening.values.pressing.discogsDetailsAreEmpty = false
        opening.pressingOffers.discogsDetails = [.lp]
        let label = bridgeDiscogsDetailLabel(detail: .remastered).text
        let fact = BridgePressingFactEdit.removeDiscogsDetail(
            detail: .remastered
        )
        try await changesPressingRows(
            "Remove \(label)",
            as: .releaseEditor(.removeReleaseDiscogsDetail),
            call: RecordedCall("releaseEdit.withPressingFact", "\(fact)"),
            shows: "Add detail",
            hides: label,
            opening: opening
        )
    }

    @Test("Add label keeps the existing labels and opens a blank row")
    func addsReleaseLabel() async throws {
        let opening = EditorFixture.opening()
        let labels =
            opening.values.pressing.labels.map(\.label) + [
                BridgeRawLabelEdit(name: "", catalogNumber: "")
            ]
        try await changesPressingRows(
            "Add label",
            as: .releaseEditor(.addReleaseLabel),
            call: RecordedCall("releaseEdit.withLabels", "\(labels)"),
            shows: "Remove Label B",
            fields: ("Label", 3),
            opening: opening
        )
    }

    @Test("Removing a label keeps the other label")
    func removesReleaseLabel() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label A", catalogNumber: "AB 100")
        ]
        try await changesPressingRows(
            "Remove Label B",
            as: .releaseEditor(.removeReleaseLabel),
            call: RecordedCall("releaseEdit.withLabels", "\(labels)"),
            shows: "Remove Label A",
            hides: "Remove Label B",
            fields: ("Label", 1)
        )
    }

    @Test("Add barcode keeps the current barcode and opens a blank row")
    func addsReleaseBarcode() async throws {
        let barcodes = ["000000000000", ""]
        try await changesPressingRows(
            "Add barcode",
            as: .releaseEditor(.addReleaseBarcode),
            call: RecordedCall("releaseEdit.withBarcodes", "\(barcodes)"),
            shows: "Remove 000000000000",
            fields: ("Barcode", 2)
        )
    }

    @Test("Removing the barcode leaves its Add control")
    func removesReleaseBarcode() async throws {
        try await changesPressingRows(
            "Remove 000000000000",
            as: .releaseEditor(.removeReleaseBarcode),
            call: RecordedCall("releaseEdit.withBarcodes", "\([String]())"),
            shows: "Add barcode",
            hides: "Remove 000000000000",
            fields: ("Barcode", 0)
        )
    }

    @Test("Choosing a country updates the pressing's release area")
    func changesReleaseCountry() async throws {
        let area = BridgeReleaseArea.country(code: "JP")
        try await choosesPressingFact(
            .area(area: area),
            from: "Country",
            choosing: area.text,
            as: .releaseEditor(.setReleaseCountry)
        )
    }

    @Test("Choosing packaging updates the pressing's packaging")
    func changesReleasePackaging() async throws {
        let label = localizedCoreString(bridgePackagingKey(packaging: .digipak))
        try await choosesPressingFact(
            .packaging(packaging: .digipak),
            from: "Packaging",
            choosing: label,
            as: .releaseEditor(.setReleasePackaging)
        )
    }

    @Test("Choosing Official shows the pressing's new status")
    func choosesReleaseStatus() async throws {
        try await choosesPressingFact(
            .status(status: .official),
            from: "Status",
            choosing: localizedCoreString(
                bridgeReleaseStatusKey(status: .official)
            ),
            as: .releaseEditor(.setReleaseStatus)
        )
    }

    @Test("Add medium adds the chosen carrier with a count of one")
    func addsMedium() async throws {
        try await addsPressingFact(
            .mediumCount(mediaCount: EditorFixture.addedMedium),
            from: "Add medium",
            choosing: bridgeMediumLabel(medium: .cassette).text,
            as: .releaseEditor(.addReleaseMedium)
        )
    }

    @Test("Add detail shows the chosen Discogs detail")
    func addsDiscogsDetail() async throws {
        try await addsPressingFact(
            .addDiscogsDetail(detail: .remastered),
            from: "Add detail",
            choosing: bridgeDiscogsDetailLabel(detail: .remastered).text,
            as: .releaseEditor(.addReleaseDiscogsDetail)
        )
    }

    private func addsPressingFact(
        _ fact: BridgePressingFactEdit,
        from name: String,
        choosing label: String,
        as interaction: Interaction
    ) async throws {
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle()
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
        let labels = [
            BridgeRawLabelEdit(name: name, catalogNumber: "AB 100"),
            BridgeRawLabelEdit(name: "Label B", catalogNumber: "CL 719"),
        ]
        try await commitsPressingText(
            name,
            replacing: "Label A",
            with: RecordedCall("releaseEdit.withLabels", "\(labels)"),
            as: .releaseEditor(.editReleaseLabel)
        )
    }

    @Test("Return commits the pressing barcode")
    func commitsReleaseBarcode() async throws {
        let barcode = "001234567890"
        try await commitsPressingText(
            barcode,
            replacing: "000000000000",
            with: RecordedCall("releaseEdit.withBarcodes", "\([barcode])"),
            as: .releaseEditor(.editReleaseBarcode)
        )
    }

    private func choosesPressingFact(
        _ fact: BridgePressingFactEdit,
        from name: String,
        choosing label: String,
        as interaction: Interaction
    ) async throws {
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle()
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
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            let nodes = try AccessibilityTree.layerNodes(in: sheet)
            let field = try #require(
                nodes.first {
                    $0.role == "AXTextField" && hasValue(old, in: $0)
                }
            )
            try EditorFixture.type(
                value,
                into: LayerControl(window: sheet, node: field),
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
        opening: FakeReleaseEditSnapshot = EditorFixture.opening()
    ) async throws {
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle(opening: opening)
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
