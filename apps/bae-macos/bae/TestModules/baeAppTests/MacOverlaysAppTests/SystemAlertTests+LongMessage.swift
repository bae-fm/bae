import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// An alert whose message would push its buttons off the screen scrolls the
/// message and keeps them on it.
extension SystemAlertTests {
    /// Far more lines than a screen holds: the display that test windows show
    /// on is tall enough for an alert of 60.
    private static let longMessage = (1...200)
        .map { "Line \($0) of a long message." }
        .joined(separator: "\n")

    private func scrollView(in alert: NSWindow) -> NSScrollView? {
        autoreleasepool {
            alert.contentView?.firstDescendant(ofType: NSScrollView.self)
        }
    }

    @Test(
        "a long message scrolls and keeps the buttons on screen",
        AppHost.foreground
    )
    func aLongMessageKeepsTheButtonsOnScreen() async throws {
        let answers = Answers()
        try await SnapshotTestSupport.withHostedWindow(
            Telling(
                answers: answers,
                message: Self.longMessage,
                buttons: [("OK", .regular), ("Copy details", .regular)]
            )
            .modalWindows(modals),
            size: NSSize(width: 900, height: 632),
            // macOS keeps a title bar on screen, and moves a window without
            // one off the screen to fit its sheet.
            styleMask: [.titled]
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            let alert = try #require(autoreleasepool { window.attachedSheet })
            let area = try LeasedDisplay.area()
            let shown = buttons(in: alert)
            for title in ["OK", "Copy details"] {
                let button = try #require(shown[title])
                let frame = alert.convertToScreen(
                    button.convert(button.bounds, to: nil)
                )
                #expect(area.contains(frame), "\(title) \(frame) in \(area)")
            }
            #expect(alert.frame.height <= window.frame.height)

            let scroll = try #require(scrollView(in: alert))
            try expectInTheColumn(scroll, of: alert)
            let document = try #require(scroll.documentView)
            // Each of the 200 lines is 16 points tall.
            #expect(document.frame.height >= 3200)
            #expect(scroll.contentView.bounds.height < document.frame.height)
            // Text that AppKit gives the keyboard to is scrolled into view,
            // which would move the message's middle there.
            try await KeyFocusScope.makeKey(alert)
            try await SnapshotTestSupport.settle(
                try #require(alert.contentView)
            )
            #expect(scroll.documentVisibleRect.minY == 0, "stays at the top")
            document.scroll(NSPoint(x: 0, y: document.frame.height))
            #expect(
                scroll.documentVisibleRect.maxY >= document.bounds.maxY,
                "\(scroll.documentVisibleRect) of \(document.bounds)"
            )
        }
    }

    /// macOS shows a legacy scroll bar beside what it scrolls when the person
    /// has scroll bars always shown, and it takes its width from the column.
    @Test(
        "a scroll bar that is always shown takes none of the message's words",
        AppHost.foreground
    )
    func anAlwaysShownScrollBarLeavesTheMessageWhole() async throws {
        let answers = Answers()
        try await withScrollBarsAlwaysShown {
            try await SnapshotTestSupport.withHostedWindow(
                Telling(
                    answers: answers,
                    message: Self.longMessage,
                    buttons: [("OK", .regular)]
                )
                .modalWindows(modals),
                size: NSSize(width: 900, height: 632),
                styleMask: [.titled]
            ) { window, _ in
                try await SnapshotTestSupport.untilSheet(
                    on: window,
                    attached: true
                )
                let alert = try #require(
                    autoreleasepool { window.attachedSheet }
                )
                let scroll = try #require(scrollView(in: alert))
                try await SnapshotTestSupport.settle(
                    try #require(alert.contentView)
                )
                try expectInTheColumn(scroll, of: alert)
                let visible = scroll.contentView.bounds.width
                #expect(visible < scroll.frame.width, "the bar takes width")
                let document = try #require(scroll.documentView)
                #expect(document.frame.width <= visible)
            }
        }
    }

    /// Expects the scrolling message in the wide alert's column: from the
    /// title's left edge to 20 points from the right one.
    private func expectInTheColumn(
        _ scroll: NSScrollView,
        of alert: NSWindow
    ) throws {
        let title = try #require(field("Error", in: alert))
        let column = scroll.convert(scroll.bounds, to: nil)
        let titleEdge = try #require(title.superview)
            .convert(title.alignmentRect(forFrame: title.frame), to: nil)
            .minX
        #expect(column.minX == titleEdge)
        #expect(column.maxX == alert.frame.width - 20)
    }

    /// Runs `body` as on a Mac whose person has scroll bars always shown.
    /// AppKit reads that choice again when System Settings posts that it
    /// changed.
    private func withScrollBarsAlwaysShown(
        _ body: () async throws -> Void
    ) async throws {
        let defaults = UserDefaults.standard
        let arguments = defaults.volatileDomain(
            forName: UserDefaults.argumentDomain
        )
        func choose(_ domain: [String: Any]) {
            defaults.setVolatileDomain(
                domain,
                forName: UserDefaults.argumentDomain
            )
            DistributedNotificationCenter.default()
                .postNotificationName(
                    Notification.Name("AppleShowScrollBarsSettingChanged"),
                    object: nil,
                    userInfo: nil,
                    deliverImmediately: true
                )
        }
        var forced = arguments
        forced["AppleShowScrollBars"] = "Always"
        choose(forced)
        defer { choose(arguments) }
        try #require(
            await SnapshotTestSupport.windowsHold {
                NSScroller.preferredScrollerStyle == .legacy
            }
        )
        try await body()
    }

    @Test(
        "Return presses the default button of an alert with a long message",
        AppHost.foreground
    )
    func returnAnswersAnAlertWithALongMessage() async throws {
        let answers = Answers()
        try await press(
            .return,
            onTheAlertOf: Telling(
                answers: answers,
                message: Self.longMessage,
                buttons: [("OK", .regular), ("Copy details", .regular)]
            )
        )
        #expect(answers.pressed == ["OK"])
    }

    @Test(
        "Escape presses Cancel on an alert with a long message",
        AppHost.foreground
    )
    func escapeCancelsAnAlertWithALongMessage() async throws {
        let answers = Answers()
        try await press(
            .escape,
            onTheAlertOf: Telling(
                answers: answers,
                message: Self.longMessage,
                buttons: [("Delete", .destructive), ("Cancel", .cancel)]
            )
        )
        #expect(answers.pressed == ["Cancel"])
    }

    @Test(
        "a short message is the alert's own text",
        AppHost.foreground
    )
    func aShortMessageStaysTheAlertsOwn() async throws {
        let answers = Answers()
        try await SnapshotTestSupport.withHostedWindow(
            Telling(
                answers: answers,
                message: "Its files will be deleted.",
                buttons: [("OK", .regular)]
            )
            .modalWindows(modals),
            size: NSSize(width: 900, height: 632)
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            let alert = try #require(autoreleasepool { window.attachedSheet })
            // The alert joins the message's last two words with a no-break
            // space.
            let words = field("Its files will be\u{00a0}deleted.", in: alert)
            #expect(words != nil, "NSAlert draws the message")
            #expect(scrollView(in: alert) == nil)
        }
    }

    /// The alert's text field that shows `words`.
    private func field(_ words: String, in alert: NSWindow) -> NSTextField? {
        autoreleasepool {
            alert.contentView.map(SnapshotTestSupport.descendants(of:))?
                .lazy
                .compactMap { $0 as? NSTextField }
                .first { $0.stringValue == words }
        }
    }
}
