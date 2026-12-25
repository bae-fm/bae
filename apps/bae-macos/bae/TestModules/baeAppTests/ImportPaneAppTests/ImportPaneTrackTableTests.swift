import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The track table of a Found folder's import pane. Spec §3.8.
@MainActor
@Suite("An import folder's track table")
struct ImportPaneTrackTableTests {
    @Test("A screen reader reads a listed length with what it is")
    func aListedLengthIsDescribed() async throws {
        try await ImportPaneFixture.open(
            candidate: ImportPaneFixture.candidate(runs: [
                Self.listed(MappingFixtures.pairedRow(1))
            ])
        ) { run in
            let texts = try AccessibilityTree.elements(
                of: run.window,
                roles: [NSAccessibility.Role.staticText.rawValue],
                subject: "the pane"
            )
            let listed = try #require(
                texts.first {
                    Self.attribute($0, kAXValueAttribute) == "3:09"
                },
                "the pane reads no listed length"
            )
            #expect(
                Self.attribute(listed, kAXHelpAttribute) == "Listed length"
            )
        }
    }

    @Test("A new answer keeps the focus, the selection and the scroll place")
    func aNewAnswerKeepsTheFocusTheSelectionAndTheTopRow() async throws {
        let rows = (1...30).map(MappingFixtures.pairedRow)
        var answer = rows
        answer[11] = Self.listed(rows[11])
        try await ImportPaneFixture.open(
            candidate: ImportPaneFixture.candidate(runs: rows)
        ) { run in
            try await run.withKeyFocus {
                let pane = try Self.paneScroll(in: run)
                pane.contentView.scroll(to: NSPoint(x: 0, y: 400))
                pane.reflectScrolledClipView(pane.contentView)
                try await run.settled()
                let field = try Self.titleField("Track 12", in: run)
                try HostedInput.click(field, in: run.window)
                try await run.settled("the title to take the keys") {
                    run.isEditingText
                }
                let editor = try #require(
                    run.window.firstResponder as? NSTextView
                )
                editor.selectAll(nil)
                try await run.settled()
                let frame = try Self.titleField("Track 12", in: run).frame
                let top = pane.contentView.bounds.origin

                run.app.handle.fakeImport.candidates.deliver(
                    ImportPaneFixture.candidate(runs: answer),
                    for: ImportPaneFixture.key
                )
                try await run.settled("the listed length to show") {
                    (try? run.lists("3:09")) == true
                }

                #expect(run.window.firstResponder === editor)
                #expect(editor.string == "Track 12")
                #expect(
                    editor.selectedRange()
                        == NSRange(location: 0, length: "Track 12".utf16.count)
                )
                #expect(pane.contentView.bounds.origin == top)
                #expect(
                    try Self.titleField("Track 12", in: run).frame == frame
                )
            }
        }
    }

    @Test("A preview that starts or stops redraws its row alone")
    func aPreviewEdgeRendersItsRowAlone() async throws {
        let rows = (1...3).map(MappingFixtures.pairedRow)
        try await ImportPaneFixture.open(
            candidate: ImportPaneFixture.candidate(runs: rows)
        ) { run in
            for previewing in [true, false] {
                var answer = rows
                answer[1] = Self.previewing(rows[1], previewing)
                let over = try await run.overBudget(
                    .importPane(.previewEdge)
                ) {
                    run.app.handle.fakeImport.candidates.deliver(
                        ImportPaneFixture.candidate(runs: answer),
                        for: ImportPaneFixture.key
                    )
                }
                let drawn = run.viewWork.work(of: "MacImportTrackRow")
                #expect(drawn?.bodies == 1)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A double click on a row's file plays it, unless the table is off")
    func aTableThatTakesNoChangePlaysNoDoubleClick() async throws {
        let rows = [MappingFixtures.pairedRow(1)]
        try await ImportPaneFixture.open(
            candidate: ImportPaneFixture.candidate(runs: rows)
        ) { run in
            try await run.withKeyFocus {
                let file = try run.textFrame("1.flac").center
                let over = try await run.overBudget(
                    .importPane(.doubleClickARowsFile),
                    settling: "the player to take the file",
                    until: { !run.calls("previewPlay").isEmpty }
                ) {
                    try run.doubleClick(at: file)
                }
                #expect(run.calls("previewPlay").count == 1)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

                var off = ImportPaneFixture.candidate(runs: rows)
                off.head.actionable = false
                run.app.handle.fakeImport.candidates.deliver(
                    off,
                    for: ImportPaneFixture.key
                )
                try await run.settled()
                try run.doubleClick(at: try run.textFrame("1.flac").center)
                try await run.settled()
                #expect(run.calls("previewPlay").count == 1)
            }
        }
    }

    @Test("A screen reader reads each row's controls in the columns' order")
    func eachRowNamesItsControlsInTheColumnsOrder() async throws {
        try await ImportPaneFixture.open(
            candidate: ImportPaneFixture.candidate(runs: [
                MappingFixtures.pairedRow(1), MappingFixtures.pairedRow(2),
            ])
        ) { run in
            let controls = try ImportPaneFixture.paneControls(in: run)
            let first = try #require(controls.firstIndex(of: "AXButton: Play"))
            let row = [
                "AXButton: Play", "AXTextField: Title",
                "AXButton: Album artist",
            ]
            #expect(Array(controls[first...]) == row + row)
        }
    }

    // MARK: - Rows

    /// The row of `run` whose source lists a length of 3:09, far from the
    /// one its audio measures.
    private static func listed(
        _ run: BridgeTrackTableRun
    ) -> BridgeTrackTableRun {
        changed(run) { $0.listedLength = .length(ms: 189_000) }
    }

    /// The row of `run` whose audio the second player holds when
    /// `previewing`.
    private static func previewing(
        _ run: BridgeTrackTableRun,
        _ previewing: Bool
    ) -> BridgeTrackTableRun {
        changed(run) { row in
            guard var audition = row.audition.fileAudition else { return }
            audition.previewing = previewing
            row.audition = .preview(audition: audition)
        }
    }

    private static func changed(
        _ run: BridgeTrackTableRun,
        _ change: (inout BridgeTrackTableRow) -> Void
    ) -> BridgeTrackTableRun {
        guard case .track(var row) = run else { return run }
        change(&row)
        return .track(row: row)
    }

    // MARK: - The window

    /// The pane's own scroll view: the tallest content in the window.
    private static func paneScroll(
        in run: HarnessWindow
    ) throws -> NSScrollView {
        let content = try #require(run.window.contentView)
        return try #require(
            SnapshotTestSupport.descendants(of: content)
                .compactMap { $0 as? NSScrollView }
                .max {
                    ($0.documentView?.frame.height ?? 0)
                        < ($1.documentView?.frame.height ?? 0)
                }
        )
    }

    /// The title field that shows `title`.
    private static func titleField(
        _ title: String,
        in run: HarnessWindow
    ) throws -> AccessibilityTree.Node {
        try #require(
            try run.elements(of: .textField)
                .first { $0.valueWords == title },
            "no title field shows \(title)"
        )
    }

    private static func attribute(
        _ element: AXUIElement,
        _ name: String
    ) -> String? {
        var value: CFTypeRef?
        guard
            AXUIElementCopyAttributeValue(element, name as CFString, &value)
                == .success
        else { return nil }
        return value as? String
    }
}
