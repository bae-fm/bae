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
        func find(_ view: NSView) -> NSScrollView? {
            if let scroll = view as? NSScrollView { return scroll }
            return view.subviews.lazy.compactMap(find).first
        }
        return autoreleasepool { alert.contentView.flatMap(find) }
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
            // The message's column is the wide alert's: from the title's left
            // edge to 20 points from the right one.
            let title = try #require(
                autoreleasepool {
                    alert.contentView.flatMap { field("Error", under: $0) }
                }
            )
            let column = scroll.convert(scroll.bounds, to: nil)
            let titleEdge = try #require(title.superview)
                .convert(title.alignmentRect(forFrame: title.frame), to: nil)
                .minX
            #expect(column.minX == titleEdge)
            #expect(column.maxX == alert.frame.width - 20)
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
            let words = autoreleasepool {
                alert.contentView.flatMap {
                    field("Its files will be\u{00a0}deleted.", under: $0)
                }
            }
            #expect(words != nil, "NSAlert draws the message")
            #expect(scrollView(in: alert) == nil)
        }
    }

    /// The text field under `view` that shows `words`.
    private func field(_ words: String, under view: NSView) -> NSTextField? {
        if let field = view as? NSTextField, field.stringValue == words {
            return field
        }
        return view.subviews.lazy.compactMap { field(words, under: $0) }.first
    }
}
