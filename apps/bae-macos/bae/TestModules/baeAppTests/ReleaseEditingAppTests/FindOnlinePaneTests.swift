import AppKit
import BaeKit
import FakeCore
import Foundation
import SwiftUI
import Testing

@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
@Suite("Find online pane")
struct FindOnlinePaneTests {
    @Test("The collapsed preview counts each pressing it sets aside")
    func collapsedPreviewCountsItsExcludedPressings() throws {
        let state = try PreviewData.searchStatePressingBoard(
            excluded: [.europe, .japan, .vinylReissue]
        )
        let excluded = state.identifiedGroups.flatMap(\.sections)
            .flatMap(\.narrowedOut)
        #expect(excluded.count == 3)
        #expect(state.narrowedOutCount == UInt32(excluded.count))
    }

    /// Nothing to list means nothing to scroll: a folder nobody has looked
    /// up yet offers the Identify button and the collapsed search alone.
    @Test("a pane with nothing to offer has no results scroller")
    func aPaneWithNothingToOfferHasNoResultsScroller() async throws {
        let size = NSSize(width: 900, height: 600)
        try await FindOnlineRendering.withHosted(
            MacFindOnline.preview(state: PreviewData.searchStateIdle),
            size: size
        ) { _, host in

            try await SnapshotTestSupport.settle(host)

            #expect(
                !(SnapshotTestSupport.descendants(of: host)
                    .contains { $0 is NSScrollView })
            )
        }
    }

    /// A failed read of the folder's text ends the run as bae's own error,
    /// whose words stay behind the notice's Details.
    @Test(
        "a failed text read shows no error words",
        arguments: [
            (FindOnlineSection.automatic, "Could not identify this folder."),
            (FindOnlineSection.search, String(localized: "Search")),
        ]
    )
    func aFailedTextReadShowsNoErrorWords(
        section: FindOnlineSection,
        shown: String
    ) async throws {
        let failure = BridgeInternalFailure(
            detail: "reading the folder: the disk did not answer"
        )

        let words = try await words(of: section, failure: failure)

        #expect(words.contains(shown))
        #expect(!words.contains(failure.detail))
    }

    /// What the pane reads out with `section` open, when reading the folder's
    /// text failed with `failure`.
    private func words(
        of section: FindOnlineSection,
        failure: BridgeInternalFailure
    ) async throws -> [String] {
        let size = NSSize(width: 900, height: 600)
        return try await FindOnlineRendering.withHosted(
            MacFindOnline.preview(
                state: PreviewData.searchState(
                    identifyState: .error(failure: failure),
                    signals: Signals(
                        bridge: BridgeSignals(text: .failed)
                    )
                ),
                openSection: section
            ),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            return try AccessibilityTree.read(of: window, subject: "the pane")
                .nodes.flatMap { [$0.textWords].compactMap { $0 } + $0.names }
        }
    }
}

/// The pane's standing notice that Discogs was never asked, above both
/// sections since neither asked it. How it looks is the
/// `import-search-discogs-bar` shot's.
@MainActor
@Suite("The Discogs-not-configured bar")
struct FindOnlineDiscogsBarTests {
    @Test("it stands over the pane until it is put away")
    func itStandsUntilPutAway() {
        let noKey =
            PreviewData.makeConfigStore(
                libraryFullWidth: false,
                discogsUsable: false
            )
            .config
        let key =
            PreviewData.makeConfigStore(
                libraryFullWidth: false,
                discogsUsable: true
            )
            .config
        #expect(MacFindOnline.showsDiscogsBar(noKey, dismissed: false))
        #expect(!MacFindOnline.showsDiscogsBar(noKey, dismissed: true))
        #expect(
            !MacFindOnline.showsDiscogsBar(key, dismissed: false),
            "a library with a token never shows the bar"
        )

        let uiStore = UiStore()
        #expect(!uiStore.discogsNoticeDismissed)
        uiStore.dismissDiscogsNotice()
        #expect(uiStore.discogsNoticeDismissed)
    }
}

@MainActor
@Suite("What picking a pressing row claims")
struct FindOnlinePressingPickTests {
    /// A row is one pressing however many sources carry it, and what picking
    /// it claims is core's answer, not the row's — the pane hands core's pick
    /// straight back through `MacPressingRow.onSelect`.
    @Test("a row sends the pick core settled for it")
    func aRowSendsTheCorePick() throws {
        let bridge = PreviewData.exactPressings[1]
        let pressing = try #require(
            Pressing(
                bridge: bridge,
                reportingTo: BugReports(RecordingBugReporter())
            )
        )

        #expect(pressing.link == bridge.pick)
        let link = pressing.link
        #expect(link.partners.count == 1)
        #expect(
            ([link.record] + link.partners).map(\.key)
                == bridge.releases.map(\.releaseId)
        )
    }

    /// A pressing only one source lists claims only that source.
    @Test("an unpaired row carries no partner")
    func anUnpairedRowCarriesNoPartner() throws {
        let bridge = PreviewData.exactPressings[0]
        let pressing = try #require(
            Pressing(
                bridge: bridge,
                reportingTo: BugReports(RecordingBugReporter())
            )
        )

        #expect(pressing.link == bridge.pick)
        #expect(pressing.link.partners.isEmpty)
        #expect(pressing.link.record.key == bridge.releases[0].releaseId)
    }
}

@MainActor
@Suite("The way into the form")
struct FindOnlineFormFocusTests {
    /// "Search manually" is a request, not a flag: the cursor goes to the
    /// form's first field on every new one, so it works after the person has
    /// clicked elsewhere.
    @Test("each new focus request moves the cursor into the first field")
    func eachRequestMovesTheCursor() async throws {
        let size = NSSize(width: 660, height: 60)
        try await SnapshotTestSupport.withHostedWindow(
            form(focusRequest: 1).frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)

            let artist = try #require(
                SnapshotTestSupport.descendants(of: host)
                    .compactMap { $0 as? NSTextField }
                    .first {
                        $0.placeholderAttributedString?.string
                            == String(localized: "Artist")
                    }
            )
            #expect(artist.currentEditor() === window.firstResponder)

            HostedInput.focus(nil, in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(artist.currentEditor() == nil)

            host.rootView.content = form(focusRequest: 1)
                .frame(width: size.width, height: size.height)
            try await SnapshotTestSupport.settle(host)
            #expect(artist.currentEditor() == nil)

            host.rootView.content = form(focusRequest: 2)
                .frame(width: size.width, height: size.height)
            try await SnapshotTestSupport.settle(host)
            #expect(artist.currentEditor() === window.firstResponder)
        }
    }

    private func form(focusRequest: Int) -> ImportSearchFormView {
        ImportSearchFormView(
            form: CandidateSearchState(),
            onCommit: { _ in },
            signals: nil,
            focusRequest: focusRequest,
            onSearch: { _ in },
        )
    }
}

/// How each shape of run draws its band — a number in the run against one
/// waiting, a code left out against one asked about, a Disc ID left out
/// against one no provider answers, a run on one source — is the
/// `identify-band-runs` shot's.
@MainActor
@Suite("The band a run shows")
struct IdentifierBandTests {
    /// A run in flight lists what has landed under its band, so the area
    /// scrolls.
    @Test("the matches landed so far list under the band")
    func landedMatchesListUnderTheBand() async throws {
        let size = NSSize(width: 900, height: 600)
        try await FindOnlineRendering.withHosted(
            MacFindOnline.preview(
                state: PreviewData.searchStateTriangulating
            ),
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            #expect(
                SnapshotTestSupport.descendants(of: host)
                    .contains { $0 is NSScrollView }
            )
        }
    }
}

/// A pick being read is not yet a pick: its row takes no second click. How the
/// row looks is the `mac.component.pressing-row.reading-*` shots'.
@MainActor
@Suite("The row a pick is being read on")
struct PickedRowTests {
    @Test("the row being read cannot be picked again")
    func theRowBeingReadCannotBePickedAgain() throws {
        let pressing = try #require(
            PreviewData.searchGroupExact.sections.flatMap(\.pressings).first
        )

        #expect(!row(pressing, loading: .followed(nil)).isPickable)
        #expect(row(pressing, loading: nil).isPickable)
    }

    private func row(
        _ pressing: Pressing,
        loading: PickReading?
    ) -> MacPressingRow {
        MacPressingRow(
            pressing: pressing,
            isImporting: false,
            isSelected: false,
            loading: loading,
            onSelect: { _ in }
        )
    }
}

/// Hosting a view over the app's own stores for the checks of its view tree.
///
/// Hosts without making the window key. Key status is process-wide: a window
/// taking it ends the field editing in whatever window had it, and these tests
/// run alongside ones that type into a field and expect it to still be
/// focused. Reading the view tree needs layout, not focus.
@MainActor
enum FindOnlineRendering {
    /// `view` framed to `size` and hosted for the length of `body`.
    static func withHosted<Value>(
        _ view: some View,
        size: NSSize,
        _ body: (NSWindow, NSView) async throws -> Value
    ) async throws -> Value {
        try await AppHostedWindow.with(
            view.frame(width: size.width, height: size.height),
            in: .mainWindow,
            size: size
        ) {
            try await body($0, $1)
        }
    }
}

@MainActor
@Suite("The pressing table's width")
struct PressingTableWidthTests {
    /// A pressing whose records state its year differently takes a wide year
    /// column. Its columns can be wider together than the pane, and the
    /// table still takes the pane's width, so the pane keeps its place beside
    /// the import list and the table's last columns go past its right edge.
    @Test("a table wider than its pane takes the pane's width")
    func aWideTableTakesThePanesWidth() async throws {
        var bridge = PreviewData.exactPressings[1]
        bridge.years = [
            BridgeYearStatement(year: 1992, catalogs: [.musicBrainz]),
            BridgeYearStatement(year: 1993, catalogs: [.discogs]),
        ]
        let pressing = try #require(
            Pressing(
                bridge: bridge,
                reportingTo: BugReports(RecordingBugReporter())
            )
        )
        let paneWidth: CGFloat = 480
        let laidOut = LaidOutWidth()
        let table = MacPressingTable(kinds: PressingKind.allCases) {
            MacPressingRow(
                pressing: pressing,
                isImporting: false,
                isSelected: false,
                onSelect: { _ in }
            )
        }
        .onGeometryChange(for: CGFloat.self) {
            $0.size.width
        } action: {
            laidOut.width = $0
        }
        .frame(width: paneWidth, alignment: .leading)

        try await SnapshotTestSupport.withHostedWindow(
            table,
            size: NSSize(width: paneWidth, height: 120)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            #expect(laidOut.width == paneWidth)
        }
    }
}

/// The width a view last laid out at.
@MainActor
private final class LaidOutWidth {
    var width: CGFloat = 0
}
