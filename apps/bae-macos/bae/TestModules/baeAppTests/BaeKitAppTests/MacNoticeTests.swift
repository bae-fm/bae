import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import BaeKitViews
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// A notice's buttons and row, and the causes its Details opens.
@MainActor
@Suite("Mac notice", .serialized)
struct MacNoticeTests {
    /// The callbacks that a notice ran, in order.
    @MainActor
    private final class Asked {
        var ways: [String] = []
    }

    @Test(
        "a notice's choice opens its targets, and the line chosen runs its own",
        AppHost.foreground
    )
    func aNoticeChoiceOpensItsTargets() async throws {
        let asked = Asked()
        try await HostedComponent.hosting(
            MacNotice(
                title: "Already in your library.",
                advice: nil,
                error: nil,
                tone: .warning,
                action: ErrorAction(
                    "View in library",
                    choices: [
                        ErrorAction.Choice(verbatim: "First album") {
                            asked.ways.append("first")
                        },
                        ErrorAction.Choice(verbatim: "Second album") {
                            asked.ways.append("second")
                        },
                    ]
                )
            )
            .frame(width: 600),
            size: NSSize(width: 600, height: 200)
        ) { notice in
            try await notice.interact(.notice(.openChoices)) {
                try notice.click("View in library")
                try await notice.settle("the menu to open") {
                    OpenMenu.line("Second album") != nil
                }
            }
            #expect(asked.ways.isEmpty)

            try await notice.interact(.notice(.pickChoice)) {
                try OpenMenu.press("Second album")
            }
            #expect(asked.ways == ["second"])
            #expect(OpenMenu.lines() == nil, "the menu closed")
        }
    }

    @Test(
        "Details opens an alert of the causes, which Copy details copies",
        AppHost.foreground
    )
    func detailsOpenInTheWindowsStack() async throws {
        try await HostedComponent.hosting(
            MacNotice(
                title: "Key not checked",
                advice: "Your key is saved.",
                error: DisplayError(line: "Could not reach the cloud."),
                tone: .warning
            )
            .frame(width: 600),
            size: NSSize(width: 600, height: 400)
        ) { notice in
            let window = notice.window
            try await notice.interact(.notice(.openDetails)) {
                try notice.click("Details")
                try await SnapshotTestSupport.untilSheet(
                    on: window,
                    attached: true
                )
            }
            let sheet = try #require(window.attachedSheet)
            let words = try notice.elements().compactMap(\.textWords)
                .map { $0.replacingOccurrences(of: "\u{00a0}", with: " ") }
            for shown in [
                "Key not checked", "Your key is saved.",
                "Could not reach the cloud.",
            ] {
                #expect(words.contains(shown), "\(words)")
            }

            // The line that the title replaces is among the causes, which
            // Copy details takes whole.
            NSPasteboard.general.clearContents()
            try await notice.interact(.notice(.copyAlertDetails)) {
                try notice.click("Copy details", in: sheet)
            }
            #expect(
                NSPasteboard.general.string(forType: .string)
                    == "Could not reach the cloud."
            )

            let content = try #require(sheet.contentView)
            let ok = try #require(
                SnapshotTestSupport.descendants(of: content)
                    .compactMap { $0 as? NSButton }
                    .first { $0.title == "OK" }
            )
            try await notice.interact(.notice(.closeDetails)) {
                HostedInput.press(ok)
                try await SnapshotTestSupport.untilSheet(
                    on: window,
                    attached: false
                )
            }
        }
    }

    /// A way into a notice or out of it, and what it runs.
    enum Way: CaseIterable {
        case retry, details, dismiss, row

        var clicked: String {
            switch self {
            case .retry: "Retry"
            case .details: "Details"
            case .dismiss: "Dismiss"
            case .row: "Could not close the library"
            }
        }

        var runs: String {
            switch self {
            case .retry: "retry"
            case .details: "details Could not reach the cloud."
            case .dismiss: "dismiss"
            case .row: "details Could not close the library"
            }
        }

        fileprivate var interaction: NoticeInteraction {
            switch self {
            case .retry: .retry
            case .details: .askForDetails
            case .dismiss: .dismiss
            case .row: .clickRow
            }
        }
    }

    @Test(
        "Retry, Details, Dismiss and a click on a row each run their own action",
        arguments: Way.allCases
    )
    func eachWayInAndOutAnswersAlone(way: Way) async throws {
        let asked = Asked()
        try await HostedComponent.hosting(
            VStack(spacing: ThemeSpace.group) {
                MacNotice(
                    error: DisplayError(
                        line: "Could not reach the cloud.",
                        detail: "refused"
                    ),
                    action: ErrorAction { asked.ways.append("retry") }
                )
                MacNotice(
                    title: "Could not close the library",
                    advice: nil,
                    error: DisplayError(
                        line: "Something went wrong.",
                        detail: "busy"
                    ),
                    look: .quiet,
                    detailsOpening: .row,
                    onDismiss: { asked.ways.append("dismiss") }
                )
            }
            .frame(width: 600)
            .environment(
                \.showErrorDetails,
                ShowErrorDetailsAction {
                    asked.ways.append("details \($0.title)")
                }
            ),
            size: NSSize(width: 600, height: 200)
        ) { notices in
            // A row that opens its causes has no Details button: the one
            // Details is the first notice's.
            _ = try notices.element("Details")
            try await notices.interact(.notice(way.interaction)) {
                try notices.click(way.clicked)
            }
            #expect(asked.ways == [way.runs])
        }
    }

    @Test("Details starts where a notice's words start, at the left in English")
    func detailsLineUpWithANoticesWordsInEnglish() async throws {
        let (words, details) = try await Self.wordsAndDetails(.leftToRight)
        #expect(
            abs(words.lowerBound - details.lowerBound) <= 1.5,
            "\(words) \(details)"
        )
    }

    @Test("Details starts where a notice's words start, at the right in Hebrew")
    func detailsLineUpWithANoticesWordsInHebrew() async throws {
        let (words, details) = try await Self.wordsAndDetails(.rightToLeft)
        #expect(
            abs(words.upperBound - details.upperBound) <= 1.5,
            "\(words) \(details)"
        )
    }

    /// Where the words of a notice with Details under them, and the word
    /// Details, are drawn across the window, in points.
    private static func wordsAndDetails(
        _ direction: LayoutDirection
    ) async throws -> (ClosedRange<CGFloat>, ClosedRange<CGFloat>) {
        let line = "Mara Quill אבגד"
        var drawn: (ClosedRange<CGFloat>, ClosedRange<CGFloat>)?
        try await HostedComponent.hosting(
            MacNotice(
                error: DisplayError(line: line, detail: "refused"),
                buttons: .below
            )
            .frame(width: 600)
            .environment(\.layoutDirection, direction),
            size: NSSize(width: 600, height: 200)
        ) { notice in
            @MainActor
            func across(_ name: String) throws -> ClosedRange<CGFloat> {
                let node = try notice.element(name)
                let picture = try SnapshotTestSupport.bitmap(
                    of: notice.host,
                    in: NSRect(
                        x: node.x,
                        y: node.y,
                        width: node.width,
                        height: node.height
                    )
                )
                let inked = picture.inkedLines().map(\.columns)
                let first = try #require(inked.map(\.lowerBound).min())
                let last = try #require(inked.map(\.upperBound).max())
                let scale = CGFloat(picture.pixelsWide) / node.width
                return node.x + CGFloat(first) / scale...node.x + CGFloat(last)
                    / scale
            }
            drawn = (try across(line), try across("Details"))
        }
        return try #require(drawn)
    }
}
