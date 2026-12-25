import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The Edit release sheet: how it closes, what a refused save leaves, and what
/// its search and its records row show. Spec §3.8.
extension ReleaseEditorPressingInteractionTests {
    @Test("Escape closes the Edit release sheet")
    func escapeClosesEditRelease() async throws {
        try await EditorFixture.open(handle: EditorFixture.handle()) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            let over = try await run.overBudget(
                .releaseEditor(.closeLibraryReleaseEditor),
                settling: "the editor to close",
                until: { run.window.attachedSheet == nil }
            ) {
                try HostedInput.keyDown(.escape, in: sheet)
            }
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A save that fails after the person accepts the loss keeps the draft")
    func aRefusedSaveWithPermissionKeepsTheDraft() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "The disk is full"
        )
        let save: EditorFixture.Save = { _, _, accepts in
            guard accepts else {
                throw BridgeError.Diagnostic(
                    category: .trackDataWouldBeLost,
                    detail: "1 track"
                )
            }
            throw refusal
        }
        try await EditorFixture.open(
            handle: EditorFixture.handle(save: save)
        ) { run in
            let sheet = try await EditorFixture.openWithEditedTitle(in: run)
            try run.press(
                try await run.layerControl(
                    named: "Save",
                    "the editor's Save button"
                )
            )
            try await run.settled("the editor to ask about the track data") {
                sheet.attachedSheet != nil
            }
            let alert = try #require(sheet.attachedSheet)
            let accept = try run.button("Save", of: alert)
            let over = try await run.overBudget(
                .releaseEditor(.refuseSaveDroppingTrackData)
            ) {
                HostedInput.press(accept)
                try await EditorFixture.waitForSaveRequest(2, in: run)
            }
            #expect(run.window.attachedSheet === sheet)
            try EditorFixture.expectTitle(
                EditorFixture.editedTitle,
                in: sheet,
                run: run
            )
            let line = try #require(DisplayError(refusal)).line
            let words = try run.layerWords(in: sheet)
            #expect(
                words.contains { $0.contains("Save failed: \(line)") },
                "the editor says \(words)"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Search opens on the releases an earlier search found")
    func searchOpensOnTheSearchesAlreadyDone() async throws {
        let found = try #require(
            PreviewData.manualSearchRun.groups.first?.titles.first
        )
        let handle = EditorFixture.handle()
        handle.fakeImport.candidateSearch.earlier.change {
            $0 = Self.settledSearch(
                .general(artist: "Harbor Kettle", album: "")
            )
        }
        try await EditorFixture.open(handle: handle) { run in
            try await EditorFixture.openEditor(in: run)
            let search = try await run.layerControl(
                named: "Search",
                "the editor's Search"
            )
            let over = try await run.overBudget(
                .releaseEditor(.openSearchOnEarlierResults),
                settling: "the search to list \(found)",
                until: {
                    try run.layerWords(in: search.window)
                        .contains { $0.contains(found) }
                }
            ) {
                try run.press(search)
            }
            #expect(run.calls("import.startCandidateSearch").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Unlink's help says what it does")
    func unlinkDescribesWhatItDoes() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle(opening: Self.linked)
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let unlink = try await run.layerElement("Unlink")
            let help = try AccessibilityTree.help(
                of: unlink.window.sheetRoot,
                roles: [kAXButtonRole],
                named: "Unlink"
            )
            #expect(
                help == [
                    "Stop linking the release to these catalog records. The metadata stays as it is."
                ]
            )
        }
    }

    @Test(
        "The record's row stands a hairline and a related space under the top of its divider"
    )
    func theRecordRowStandsCloseUnderItsDivider() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle(opening: Self.linked)
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let unlink = try await run.layerElement("Unlink")
            let sheet = unlink.window
            // The row's top is that of its tallest element, the records'
            // links or Unlink.
            let middle = unlink.node.y + unlink.node.height / 2
            let rowTop = try #require(
                try AccessibilityTree.layerNodes(in: sheet)
                    .filter {
                        $0.role != kAXGroupRole && $0.y < middle
                            && $0.y + $0.height > middle
                            && $0.height < 2 * unlink.node.height
                    }
                    .map(\.y)
                    .min()
            )
            let rowTopOnScreen = sheet.sheetRoot.frame.maxY - rowTop
            let content = try #require(sheet.contentView)
            let layer = try #require(content.layer)
            func layers(under layer: CALayer) -> [CALayer] {
                [layer] + (layer.sublayers ?? []).flatMap(layers)
            }
            let hairlines = layers(under: layer)
                .filter {
                    abs($0.bounds.height - ThemeSpace.hairline) < 0.01
                        && $0.bounds.width > unlink.node.width
                }
                .map {
                    sheet.convertToScreen(
                        content.convert(
                            $0.convert($0.bounds, to: layer),
                            to: nil
                        )
                    )
                }
            let dividerTop =
                rowTopOnScreen + ThemeSpace.related + ThemeSpace.hairline
            #expect(
                hairlines.contains { abs($0.maxY - dividerTop) < 0.5 },
                "no divider with its top at \(dividerTop): \(hairlines)"
            )
        }
    }

    /// The editor's form for a release that links to catalog records.
    private static var linked: FakeReleaseEditSnapshot {
        var opening = EditorFixture.opening
        opening.head?.records = PreviewData.boardRecords("fixture-release")
        return opening
    }
}
