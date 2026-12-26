import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What a screen reader reads of a person's editor and its Link sheet.
///
/// Spec, §2.3, *Editing a person*.
@MainActor
@Suite("A screen reader in a person's editor")
struct PersonEditorAccessibilityTests {
    @Test("VoiceOver reads the editor in the order it shows, Save last")
    func aScreenReaderReadsThePersonsEditorInOrder() async throws {
        try await PersonEditorFixture.open { _, editor in
            let read = try Self.controls(in: editor)

            let shown = [
                ("AXHeading", "Pictures"),
                ("AXImage", "Kept in your library"),
                ("AXButton", "Browse sources…"),
                ("AXButton", "Add picture…"),
                ("AXPopUpButton", "Source"),
                ("AXRadioButton", "English"),
                ("AXRadioButton", "Svenska"),
                ("AXPopUpButton", "Source"),
                ("AXPopUpButton", "Source"),
                ("AXHeading", "Other names"),
                ("AXTextField", "Other name"),
                ("AXButton", "Remove"),
                ("AXTextField", "Another name"),
                ("AXButton", "+ Add"),
                ("AXHeading", "Linked to"),
                ("AXLink", "Discogs 284731"),
                ("AXButton", "Link MusicBrainz…"),
                ("AXButton", "Cancel"),
                ("AXButton", "Save"),
            ]
            #expect(read == shown.map { "\($0) \($1)" })
        }
    }

    @Test("The Link sheet opens in its name field, which VoiceOver reads first")
    func aScreenReaderReadsTheLinkSheetFromItsNameField() async throws {
        try await PersonEditorFixture.open { run, editor in
            let sheet = try await run.openLinkSheet(over: editor)

            let focused = try AccessibilityTree.layerNodes(in: sheet)
                .filter { $0.focused == true }
            #expect(focused.flatMap(\.names) == ["Name"])
            let read = try Self.controls(in: sheet)
            let shown = [
                ("AXTextField", "Name"),
                ("AXButton", "Artist, the test group, mb-1"),
                ("AXButton", "Artist, the other one, mb-2"),
                ("AXButton", "Cancel"),
                ("AXButton", "Link"),
            ]
            #expect(read == shown.map { "\($0) \($1)" })
        }
    }

    @Test("VoiceOver opens and closes the menu of a text's source")
    func aScreenReaderOpensAndClosesASourceMenu() async throws {
        try await PersonEditorFixture.open { run, _ in
            let popUp = try AccessibilityTree.element(
                of: run.window,
                role: kAXPopUpButtonRole,
                saying: "Discogs",
                subject: "the name's source"
            )
            func expanded() -> Bool? {
                AccessibilityTree.yesOrNo(kAXExpandedAttribute, of: popUp)
            }
            #expect(expanded() == false)

            let over = try await run.overBudget(
                .personEditor(.openSourceMenu),
                settling: "the menu to open",
                until: { expanded() == true }
            ) {
                #expect(
                    AXUIElementPerformAction(popUp, kAXPressAction as CFString)
                        == .success
                )
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            try HostedMenus.close()
            try await run.settled("the menu to close") { expanded() == false }
        }
    }

    /// The role and name of each heading, picture and control a screen reader
    /// reads in `sheet`, in order.
    private static func controls(in sheet: NSWindow) throws -> [String] {
        let spoken: Set<String> = [
            "AXHeading", "AXImage", "AXButton", "AXPopUpButton", "AXLink",
            "AXRadioButton", "AXTextField",
        ]
        return try AccessibilityTree.layerNodes(in: sheet)
            .filter { spoken.contains($0.role) }
            .map { "\($0.role) \($0.names.first ?? "")" }
    }
}
