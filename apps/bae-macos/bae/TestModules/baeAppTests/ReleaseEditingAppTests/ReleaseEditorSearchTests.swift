import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI
import Testing

@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The typed search of a library release's editor, on the app's own core: the
/// catalog that answers it is the test's server.
@MainActor
@Suite("The release editor's catalog search")
struct ReleaseEditorSearchTests {
    private static let size = NSSize(width: 1_000, height: 800)
    private static let found = "Lanterns of the Quay"

    @Test(
        "a search lists the release the catalog answers with",
        AppHost.foreground
    )
    func aSearchListsTheCatalogsRelease() async throws {
        let editor = try await AppHostedWindow.store(ReleaseEditor.self)
        let importer = try await AppHostedWindow.store(Importer.self)
        let releaseId = try await AppHostedWindow.firstReleaseId()
        let session = ReleaseMetadataEditSession(
            releaseId: releaseId,
            opened: try await editor.openReleaseEdit(releaseId),
            commands: editor.editCommands()
        )
        let counter = ViewWorkCounter()
        try await TestCatalogs.serving([
            TestCatalogs.Answer(
                part: "/ws/2/release?query=",
                json: """
                    {"releases":[{"id":"release-quay",\
                    "title":"\(Self.found)","date":"1998",\
                    "artist-credit":[{"name":"The Harbor Kettle Choir"}],\
                    "release-group":{"id":"group-quay"},\
                    "media":[{"format":"CD"}]}]}
                    """
            )
        ]) {
            try await AppHostedWindow.with(
                ReleaseEditorView(
                    session: session,
                    displayName: "Album Title",
                    images: .release,
                    onSaved: { _ in }
                )
                .frame(width: Self.size.width, height: Self.size.height)
                .environment(\.viewWorkCounter, counter),
                in: .mainWindow,
                size: Self.size
            ) { window, host in
                try AppHostedWindow.putOnDisplay(window)
                let core = try await GridHost.core()
                try await enterSearchQuery(
                    "Harbor Kettle",
                    in: window,
                    host: host,
                    core: core
                )
                let searchKey = bridgeReidentifyKey(releaseId: releaseId)
                try await submitSearch(
                    in: window,
                    core: core,
                    head: {
                        try #require(
                            importer.subscribeCandidateSearchHead(searchKey)
                        )
                    },
                    results: {
                        try #require(
                            importer.subscribeCandidateSearchCards(searchKey)
                        )
                    },
                    counting: counter
                )
            }
        }
    }

    private func enterSearchQuery(
        _ artist: String,
        in window: NSWindow,
        host: NSView,
        core: BaeKitServices.AppService
    ) async throws {
        // The editor draws once the release's parts have arrived.
        try await Wait.untilSettled(
            "the editor to offer Search",
            window: window,
            core: core
        ) {
            try searchButton(in: window) != nil
        }
        let button = try #require(try searchButton(in: window))
        try HostedInput.press(
            at: NSPoint(
                x: button.x + button.width / 2,
                y: window.frame.height - button.y - button.height / 2
            ),
            in: window
        )
        try await Wait.untilSettled(
            "the search form to show",
            window: window,
            core: core
        ) {
            artistField(in: host) != nil
        }
        let field = try #require(artistField(in: host))
        #expect(HostedInput.focus(field, in: window))
        let typing = try #require(field.currentEditor() as? NSTextView)
        typing.insertText(artist, replacementRange: typing.selectedRange())
        // The field shows the text as soon as it is typed; the form draws it
        // as its own, fields and all, when it enables its Search, so the
        // count of the search that follows holds none of the typing's work.
        try await Wait.untilSettled(
            "the search form to take the artist",
            window: window,
            core: core
        ) {
            try field.stringValue == artist
                && !searchButtons(in: window).contains { !$0.enabled }
        }
    }

    private func submitSearch(
        in window: NSWindow,
        core: BaeKitServices.AppService,
        head: () throws -> CandidateSearchHeadSubscription,
        results: () throws -> CandidateSearchCardsSubscription,
        counting counter: ViewWorkCounter
    ) async throws {
        // The search has ended once its head says a catalog found a release
        // and its cards list that release; the cards can come before the last
        // catalog ends, so the count waits for both.
        let finished = Recorded(false)
        let listed = Recorded(false)
        let readFailure = Recorded<(any Error)?>(nil)
        let headRead = try ScreenSubscription(
            head(),
            unanswered: nil,
            onValue: { head in
                finished.change { $0 = head.typed?.status == .found }
            },
            onError: { error in readFailure.change { $0 = error } }
        )
        defer { headRead.stop() }
        let resultsRead = try ScreenSubscription(
            results(),
            unanswered: nil,
            onValue: { cards in
                listed.change {
                    $0 = cards.groups.contains {
                        $0.titles.contains(Self.found)
                    }
                }
            },
            onError: { error in readFailure.change { $0 = error } }
        )
        defer { resultsRead.stop() }
        try await CountedInteraction.run(
            "the editor's typed search",
            counter: counter,
            settle: {
                try await Wait.untilSettled(window: window, core: core)
            },
            body: {
                try HostedInput.keyDown(.return, in: window)
                try await Wait.until {
                    if let error = readFailure.value { throw error }
                    return finished.value && listed.value
                }
                try await Wait.untilSettled(
                    "the search results to settle",
                    window: window,
                    core: core
                )
            }
        )
        let over = WorkBudgets.overBudget(.searchCatalog, counter: counter)
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        let nodes =
            try AccessibilityTree.read(of: window, subject: "the search").nodes
        #expect(
            nodes.contains { node in
                [node.title, node.description, node.textWords]
                    .contains { $0?.contains(Self.found) == true }
            }
        )
    }

    /// The identify bar's Search, the only button of that name while no search
    /// is open.
    private func searchButton(in window: NSWindow) throws
        -> AccessibilityTree.Node?
    {
        try searchButtons(in: window).first { $0.enabled }
    }

    /// The buttons named Search: the identify bar's, and the search form's
    /// once the search is open.
    private func searchButtons(in window: NSWindow) throws
        -> [AccessibilityTree.Node]
    {
        let name = String(localized: "Search")
        return try AccessibilityTree.read(of: window, subject: "the editor")
            .nodes
            .filter {
                $0.role == "AXButton"
                    && ($0.title == name || $0.description == name)
            }
    }

    private func artistField(in host: NSView) -> NSTextField? {
        SnapshotTestSupport.descendants(of: host)
            .compactMap { $0 as? NSTextField }
            .first {
                $0.placeholderAttributedString?.string
                    == String(localized: "Artist")
            }
    }
}
