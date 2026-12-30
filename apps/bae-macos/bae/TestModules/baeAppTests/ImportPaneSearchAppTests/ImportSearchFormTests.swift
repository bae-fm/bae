import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What the person types into the search form of the import pane, and what
/// the form does with it. Spec §3.5.
@MainActor
@Suite("Import search form")
struct ImportSearchFormTests {
    @Test
    func aValueAScreenReaderSetsIsNotCompleted() async throws {
        let pane = FormPane(signals: Self.scanned)
        try await Self.hosting(pane) { form in
            try await form.interact(.searchForm(.setAlbumByScreenReader)) {
                try Self.setValue("Cop", of: "Album", in: form.window)
            }

            #expect(try form.textField("Album").valueWords == "Cop")
            try await Self.leaveFields(form)
            #expect(pane.stored.searchAlbum == "Cop")
        }
    }

    @Test
    func aSuggestionThatArrivesWhileTypingKeepsTheTypedText() async throws {
        let pane = FormPane(signals: nil)
        try await Self.hosting(pane) { form in
            try await form.focusTextField("Album")
            try HostedInput.type("Cop", in: form.window)
            pane.signals = Self.scanned
            try await form.settle()
            #expect(try form.textField("Album").valueWords == "Cop")

            try await form.interact(.searchForm(.completeTypedText)) {
                try HostedInput.type("p", in: form.window)
            }
            #expect(
                try form.textField("Album").valueWords == "Copper Sky"
            )
            try await Self.leaveFields(form)
            #expect(pane.stored.searchAlbum == "Copper Sky")
        }
    }

    @Test
    func searchIsOffWhileTheOpenFieldsAreEmpty() async throws {
        let pane = FormPane(signals: Self.scanned)
        try await Self.hosting(pane) { form in
            #expect(try !form.element("Search").enabled)
            try await form.interact(.searchForm(.pressSearchWithNothing)) {
                try form.click("Search")
            }

            try await form.interact(.searchForm(.openBarcodeSearch)) {
                try form.click("Barcode")
            }
            let barcode = try #require(
                try form.elements()
                    .first {
                        $0.role == NSAccessibility.Role.textField.rawValue
                    }
            )
            try HostedInput.click(barcode, in: form.window)
            try await form.settle("the barcode field to take the keys") {
                form.window.firstResponder is NSTextView
            }
            try await form.interact(.searchForm(.returnWithNothing)) {
                try HostedInput.keyDown(.return, in: form.window)
            }

            #expect(pane.searches == 0)
        }
    }

    @Test
    func searchManuallyStartsArtistWithTheFoldersFirstText() async throws {
        let pane = FormPane(signals: Self.scanned)
        try await HostedComponent.hosting(
            ManualSearch(pane: pane)
                .environment(
                    PreviewData.makeConfigStore(
                        libraryFullWidth: false,
                        discogsUsable: true
                    )
                ),
            size: NSSize(width: 660, height: 460)
        ) { page in
            try await page.interact(.searchForm(.searchManually)) {
                try page.click("Search manually")
            }

            #expect(pane.stored.searchArtist == "Copper Sky")
            #expect(
                try page.textField("Artist").valueWords == "Copper Sky"
            )
            // The cursor is in the form's first field.
            let editor = try #require(page.window.firstResponder as? NSTextView)
            #expect(editor.string == "Copper Sky")
        }
    }

    @Test
    func theFormNamesItsControlsAndTabsThroughThemInOrder() async throws {
        let pane = FormPane(signals: Self.scanned)
        try await Self.hosting(pane) { form in
            let named = ["General", "Catalog #", "Barcode", "Artist", "Album"]
            let read = try form.elements()
                .flatMap(\.names)
                .filter { named.contains($0) || $0 == "Search" }
            #expect(read == named + ["Search"])

            try await form.focusTextField("Artist")
            try await form.interact(.searchForm(.tabToAlbum)) {
                try HostedInput.keyDown(.tab, in: form.window)
            }
            try HostedInput.type("O", in: form.window)
            try await form.settle()
            #expect(try form.textField("Album").valueWords == "O")
        }
    }

    @Test
    func theFormSaysItReadsTheArtworkExceptForABarcode() async throws {
        let pane = FormPane(signals: Self.scanned)
        let note = "Reading the artwork for suggestions…"
        try await Self.hosting(pane) { form in
            #expect(try form.elements().contains { $0.textWords == note })

            try await form.interact(.searchForm(.openBarcodeSearch)) {
                try form.click("Barcode")
            }

            #expect(try !form.elements().contains { $0.textWords == note })
        }
    }

    @Test
    func theFormSaysWhichImageOfTheArtworkItReads() async throws {
        let pane = FormPane(signals: Self.scanned)
        pane.artworkImage = BridgeArtworkImageNumber(position: 3, total: 9)
        try await Self.hosting(pane) { form in
            let note = "Reading the artwork for suggestions, 3 of 9…"
            let elements = try form.elements()
            #expect(elements.contains { $0.textWords == note })
        }
    }

    @Test
    func whatWasTypedIsKeptWhenTheFormGoes() async throws {
        let pane = FormPane(signals: Self.scanned)
        try await Self.hosting(pane) { form in
            try await form.focusTextField("Artist")
            try HostedInput.type("Od", in: form.window)
            try await form.settle()
            #expect(pane.stored.searchArtist == "")

            pane.showsForm = false
            try await form.settle()

            #expect(pane.stored.searchArtist == "Od")
        }
    }

    // MARK: - The hosted form

    /// The folder's text while its artwork is still being read.
    private static let scanned = Signals(
        bridge: BridgeSignals(
            text: .scanning(catalogs: [], freeText: ["Copper Sky"])
        )
    )

    private static func hosting(
        _ pane: FormPane,
        _ body: (HostedComponent) async throws -> Void
    ) async throws {
        try await HostedComponent.hosting(
            Form(pane: pane),
            size: NSSize(width: 420, height: 260),
            body
        )
    }

    /// Takes the keys from the form's fields, which stores what they hold.
    private static func leaveFields(_ form: HostedComponent) async throws {
        HostedInput.focus(nil, in: form.window)
        try await form.settle()
    }

    /// Sets the value of the field named `name` through the accessibility
    /// API, as a screen reader does.
    private static func setValue(
        _ value: String,
        of name: String,
        in window: NSWindow
    ) throws {
        let field = try AccessibilityTree.element(
            of: window,
            role: kAXTextFieldRole,
            saying: name,
            subject: "the search form"
        )
        #expect(
            AXUIElementSetAttributeValue(
                field,
                kAXValueAttribute as CFString,
                value as CFString
            ) == .success
        )
    }
}

/// What the pane around the form stores and gives it.
@MainActor
@Observable
private final class FormPane {
    var stored = CandidateSearchState()
    var signals: Signals?
    var artworkImage: BridgeArtworkImageNumber?
    var showsForm = true
    var openSection = FindOnlineSection.automatic
    private(set) var searches = 0

    init(signals: Signals?) {
        self.signals = signals
    }

    func search() {
        searches += 1
    }
}

private struct Form: View {
    let pane: FormPane

    var body: some View {
        VStack(spacing: 0) {
            if pane.showsForm {
                ImportSearchFormView(
                    form: pane.stored,
                    onCommit: { pane.stored = $0 },
                    signals: pane.signals,
                    artworkImage: pane.artworkImage,
                    focusRequest: 0,
                    onSearch: { _ in pane.search() }
                )
            }
        }
        .frame(maxHeight: .infinity, alignment: .top)
    }
}

/// Find online over a run that found nothing, which offers *Search manually*.
private struct ManualSearch: View {
    let pane: FormPane

    var body: some View {
        MacFindOnline(
            state: PreviewData.searchState(
                identifyState: .notFoundAnywhere(run: nil),
                signals: pane.signals
            ),
            onBack: nil,
            onCancelIdentification: nil,
            form: pane.stored,
            onCommitForm: { pane.stored = $0 },
            onSearch: { _ in pane.search() },
            onRetrySearch: {},
            onOpenSettings: {},
            onToggleLookup: { _ in },
            onRetryFailed: {},
            onRetryCover: nil,
            onEditTitleSearch: { _, _ in },
            onSelect: { _ in },
            onKeepOwnDraft: nil,
            onLinkSharedAlbum: nil,
            openSection: pane.openSection,
            onOpenSection: { pane.openSection = $0 },
            showsDiscogsBar: false,
            onDismissDiscogsBar: {}
        )
    }
}
