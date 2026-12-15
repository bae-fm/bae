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

    @Test("a search lists the release the catalog answers with")
    func aSearchListsTheCatalogsRelease() async throws {
        let editor = try await AppHostedWindow.store(ReleaseEditor.self)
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
                try await AppHostedWindow.putOnDisplay(window)
                try await search(
                    for: "Harbor Kettle",
                    in: window,
                    host: host,
                    counting: counter
                )
            }
        }
    }

    /// Opens the editor's Search, types `artist`, presses Return and waits for
    /// the catalog's release to list, with `counter` counting from the Return.
    private func search(
        for artist: String,
        in window: NSWindow,
        host: NSView,
        counting counter: ViewWorkCounter
    ) async throws {
        let core = try await GridHost.core()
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
        try await Wait.untilSettled(
            "the search form to take the artist",
            window: window,
            core: core
        ) {
            field.stringValue == artist
        }
        try await CountedInteraction.run(
            "the editor's typed search",
            counter: counter,
            core: core
        ) {
            try HostedInput.keyDown(.return, in: window)
            try await Wait.untilSettled(
                "the search to list \(Self.found)",
                window: window,
                core: core
            ) {
                try AccessibilityTree.read(of: window, subject: "the search")
                    .nodes
                    .contains { node in
                        [node.title, node.description, node.textWords]
                            .contains { $0?.contains(Self.found) == true }
                    }
            }
        }
        let over = WorkBudgets.overBudget(.searchCatalog, counter: counter)
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
    }

    /// The identify bar's Search, the only button of that name while no search
    /// is open.
    private func searchButton(in window: NSWindow) throws
        -> AccessibilityTree.Node?
    {
        let name = String(localized: "Search")
        return try AccessibilityTree.read(of: window, subject: "the editor")
            .nodes
            .first {
                $0.role == "AXButton" && $0.enabled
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
