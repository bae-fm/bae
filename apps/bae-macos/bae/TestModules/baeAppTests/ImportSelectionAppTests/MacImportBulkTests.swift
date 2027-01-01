import AppKit
import BaeKit
import BaeKitServices
import SwiftUI
import Testing

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The card a selection of several folders is acted on through: what it lists,
/// what each row says it applies to, and where the card sits in the pane.
@MainActor
@Suite("The import bulk-selection pane")
struct MacImportBulkTests {
    private static let paneSize = NSSize(width: 900, height: 700)

    /// Where imported files go is a question for a library whose home is
    /// elsewhere, in the cloud or on another computer, and it belongs to the import row: one pop-up in the card, before
    /// the row's count, which takes the clicks over it and adds no row.
    @Test(
        "the destination pop-up is drawn for a library kept elsewhere",
        AppHost.foreground
    )
    func theDestinationFollowsWhereTheLibraryIsKept() async throws {
        try await Self.withHostedPane(configStore: PreviewData.configStore()) {
            _,
            host in
            try await SnapshotTestSupport.settle(host)
            #expect(try Self.popUps(in: host).isEmpty)
        }

        try await Self.withHostedPane(
            configStore: PreviewData.connectedConfigStore(
                storage: PreviewData.previewStorage
            )
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let popUps = try Self.popUps(in: host)
            #expect(popUps.count == 1)
            let popUp = try #require(popUps.first)
            #expect(
                try HostedMenus.opens(popUp, in: host),
                "a click on the pop-up reaches it, not the row around it"
            )
        }
        // The Mac that keeps the library has one place for an import.
        try await Self.withHostedPane(
            configStore: PreviewData.connectedConfigStore(
                storage: .ownComputer(computer: nil)
            )
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            #expect(try Self.popUps(in: host).isEmpty)
        }
        // The pop-up is a little taller than the count beside it, so the row
        // grows by that, never by a row of its own.
        let growth =
            Self.cardSize(showsStorageChoices: true).height
            - Self.cardSize(showsStorageChoices: false).height
        #expect(
            (0..<12).contains(growth),
            "the pop-up sits on the Import row and adds no row: \(growth)"
        )
    }

    // MARK: - Staging

    /// Two selected folders: one with a draft to import, one whose signals
    /// disagree.
    /// A row that applies to one of them is drawn beside rows that apply to
    /// both, which is what the card is for.
    private static let selectedKeys = [
        PreviewData.importTabCandidate.key,
        PreviewData.importTabDisagreementCandidate.key,
    ]

    /// What the two selected folders offer, as core would summarize it.
    private static func selection() -> ImportSelection {
        PreviewData.selectedImportTabPair()
    }

    private static func card(
        showsStorageChoices: Bool = false
    ) -> MacImportSeveral {
        card(
            offers: ImportCandidateActionOffer.selection(selection().summary),
            showsStorageChoices: showsStorageChoices
        )
    }

    private static func card(
        offers: [ImportCandidateActionOffer],
        showsStorageChoices: Bool = false
    ) -> MacImportSeveral {
        MacImportSeveral(
            selectedCount: selectedKeys.count,
            offers: offers,
            isRunning: false,
            showsStorageChoices: showsStorageChoices,
            importDestination: { .cloud },
            onSelectDestination: { _ in },
            onPerform: { _ in }
        )
    }

    /// The pane over two selected folders, with room for the card to center.
    private static func withHostedPane<Value>(
        configStore: ConfigStore,
        _ body: (NSWindow, HostedView<AnyView>) async throws -> Value
    ) async throws -> Value {
        try await SnapshotTestSupport.withHostedWindow(
            AnyView(
                pane(selection: selection(), configStore: configStore)
                    .environment(BugReports.recording())
            ),
            size: paneSize
        ) {
            try await body($0, $1)
        }
    }

    /// What the pane under test sends.
    @MainActor
    private final class Sent {
        var destinations: [BridgeImportDestination] = []
        var actions: [BridgeCandidateAction] = []
    }

    /// The same pane, with the count of its views' work.
    private static func withCountedPane(
        selection: ImportSelection = selection(),
        configStore: ConfigStore = PreviewData.configStore(),
        sent: Sent = Sent(),
        _ body: (HostedComponent) async throws -> Void
    ) async throws {
        try await HostedComponent.hosting(
            pane(selection: selection, configStore: configStore, sent: sent),
            size: paneSize,
            body
        )
    }

    private static func pane(
        selection: ImportSelection,
        configStore: ConfigStore,
        sent: Sent = Sent()
    ) -> some View {
        MacImportBulk(
            onSelectDestination: { sent.destinations.append($0) },
            onPerform: { sent.actions.append($0.action) }
        )
        .environment(selection)
        .environment(configStore)
        .background(Theme.background)
        .frame(width: paneSize.width, height: paneSize.height)
    }

    private static func syncingConfigStore() -> ConfigStore {
        PreviewData.connectedConfigStore(storage: PreviewData.previewStorage)
    }

    /// The two folders with Identify under way, which core never answers.
    private static func identifyingSelection() -> ImportSelection {
        let selection = ImportSelection.onList(
            operations: .stub(
                run: { _, _, _, _ in try await Task.neverAnswers() }
            )
        )
        selection.apply(PreviewData.importTabPairSelection())
        selection.start(.identify, uiStore: UiStore()) { _, run in
            _ = await run()
        }
        return selection
    }

    /// Presses the button named `name` as a screen reader does.
    private static func pressByScreenReader(
        _ name: String,
        in window: NSWindow
    ) throws {
        let buttons = try AccessibilityTree.elements(
            of: window,
            roles: [kAXButtonRole, kAXPopUpButtonRole, kAXMenuButtonRole],
            subject: "the bulk pane"
        )
        let button = try #require(
            try buttons.first {
                try AccessibilityTree.Reader.string(
                    $0,
                    kAXDescriptionAttribute
                ) == name
            },
            "no button is named \(name)"
        )
        #expect(
            AXUIElementPerformAction(button, kAXPressAction as CFString)
                == .success,
            "the press reaches \(name)"
        )
    }

    private static func cardSize(showsStorageChoices: Bool) -> NSSize {
        NSHostingView(
            rootView: card(showsStorageChoices: showsStorageChoices)
                .environment(BugReports.recording())
        )
        .fittingSize
    }

    /// The destination choice is the pop-up the hosted tree holds.
    private static func popUps(in host: NSView) throws -> [NSRect] {
        try HostedMenus.controls(in: host)
    }
}

extension MacImportBulkTests {
    // MARK: - Keys

    /// Tab goes through the rows of the pane under test, and Space presses
    /// *Skip selected*. A row that fits no folder takes no focus.
    private static func tabThroughAndPressSkip(
        _ component: HostedComponent,
        sent: Sent
    ) async throws {
        @MainActor
        func tab(_ steps: Int) async throws -> [[String]] {
            try await AccessibilityTree.tabWalk(
                in: component.window,
                host: component.host,
                steps: steps,
                subject: "the bulk pane"
            )
        }
        try await SnapshotTestSupport.withKeyboardNavigation(
            in: component.window
        ) {
            // Space acts only in the key window.
            try await SnapshotTestSupport.withKeyWindow(
                component.window,
                settle: { try await component.settle() }
            ) {
                try await component.settle()
                let walk = try await tab(6)
                #expect(
                    walk == [
                        ["\(kAXButtonRole) Import Cloud 1"],
                        ["\(kAXPopUpButtonRole) Import to"],
                        ["\(kAXButtonRole) Reset to file metadata 2"],
                        ["\(kAXButtonRole) Clear metadata 2"],
                        ["\(kAXButtonRole) Skip selected 2"],
                        ["\(kAXButtonRole) Reveal in Finder 2"],
                    ]
                )
                // Tab goes round from the last row, so these presses end at
                // *Skip selected*.
                let again = try await tab(5)
                #expect(
                    again.last == ["\(kAXButtonRole) Skip selected 2"],
                    "\(again)"
                )
                try await component.interact(.importBulk(.pressRow)) {
                    try HostedInput.keyDown(.space, in: component.window)
                }
                #expect(sent.actions == [.skip])
            }
        }
    }

    // MARK: - Presses

    @Test("A press on a row runs its action, and a row that is off takes none")
    func aPressOnARowPassesItsOffer() async throws {
        let sent = Sent()
        try await Self.withCountedPane(sent: sent) { component in
            try await component.interact(.importBulk(.pressRow)) {
                try component.click("Skip selected 2")
            }
            #expect(sent.actions == [.skip])
            try await component.interact(.importBulk(.pressRowThatIsOff)) {
                #expect(
                    try !component.element("Combine as one release 0").enabled
                )
                try component.click("Combine as one release 0")
            }
            #expect(sent.actions == [.skip])
        }
    }

    @Test(
        "A destination picked on the Import row is sent, and nothing is imported",
        AppHost.foreground
    )
    func aPressOnTheDestinationsMenuSendsNoImport() async throws {
        let sent = Sent()
        try await Self.withCountedPane(
            configStore: Self.syncingConfigStore(),
            sent: sent
        ) { component in
            try await component.interact(.importBulk(.openDestinationMenu)) {
                try component.click("Import to")
            }
            try await component.interact(.importBulk(.pickDestination)) {
                try OpenMenu.press("This Mac")
            }
            #expect(sent.destinations == [.thisDevice])
            #expect(sent.actions.isEmpty)
        }
    }

    @Test(
        "A running action takes no second press, and Cancel ends it",
        AppHost.foreground
    )
    func aRunningActionTakesNoPressAndCancels() async throws {
        let selection = Self.identifyingSelection()
        let sent = Sent()
        try await Self.withCountedPane(
            selection: selection,
            configStore: Self.syncingConfigStore(),
            sent: sent
        ) { component in
            try await component.interact(.importBulk(.pressWhileRunning)) {
                try component.click("Skip selected 2")
                try component.click("Import to")
                // A screen reader's press runs a button's action, as Space
                // does.
                try Self.pressByScreenReader(
                    "Skip selected 2",
                    in: component.window
                )
                try Self.pressByScreenReader("Import to", in: component.window)
            }
            #expect(sent.actions.isEmpty)
            #expect(OpenMenu.lines() == nil)
            // Core never answers the action, so Cancel alone ends it.
            #expect(selection.isRunning)
            try await component.interact(.importBulk(.cancel)) {
                try component.click("Cancel")
            }
            #expect(!selection.isRunning)
            #expect(
                try component.elements()
                    .allSatisfy {
                        !$0.names.contains("Cancel")
                    }
            )
            // The rows and the destination take presses again.
            try await component.interact(.importBulk(.pressRow)) {
                try component.click("Skip selected 2")
            }
            #expect(sent.actions == [.skip])
            try await component.interact(.importBulk(.openDestinationMenu)) {
                try component.click("Import to")
            }
            try await component.interact(.importBulk(.pickDestination)) {
                try OpenMenu.press("This Mac")
            }
            #expect(sent.destinations == [.thisDevice])
        }
    }

    /// The names are the ones VoiceOver reads.
    @Test(
        "VoiceOver reads each row as its name and count, and Tab goes through them",
        AppHost.foreground
    )
    func theRowsHaveNamesInOrderAndTakeFocus() async throws {
        let sent = Sent()
        try await Self.withCountedPane(
            configStore: Self.syncingConfigStore(),
            sent: sent
        ) { component in
            try await component.settle()
            // Tab goes first: once a test has read the tree, SwiftUI's rows
            // in it no longer say which one has the focus.
            try await Self.tabThroughAndPressSkip(component, sent: sent)
            let controls = try component.elements()
                .filter {
                    $0.role == kAXButtonRole || $0.role == kAXPopUpButtonRole
                        || $0.role == kAXMenuButtonRole
                }
                .compactMap(\.controlName)
            #expect(
                controls == [
                    "Import Cloud 1", "Import to", "Combine as one release 0",
                    "Reset to file metadata 2", "Clear metadata 2",
                    "Skip selected 2", "Reveal in Finder 2",
                ]
            )
        }
    }
}
