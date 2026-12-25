import BaeKit
import IosComponents
import SwiftUI
import UIKit
import XCTest

@testable import baeAppTestSupport

final class IosAlertTests: HostedTestCase {
    @MainActor
    func testALongErrorKeepsTheButtonsOnScreen() async throws {
        let line = "The playlist could not be saved."
        let screen = try await HostedScreen.viewOnFakeHost(
            longFailure(line),
            for: self
        )

        try await assertOnScreen(screen, title: line, buttons: ["Cancel", "Retry"])
        let scrolls = screen.views(of: UIScrollView.self)
        XCTAssertEqual(scrolls.count, 1)
        let words = try XCTUnwrap(scrolls.first)
        XCTAssertEqual(words.contentOffset.y, -words.adjustedContentInset.top)
        XCTAssertGreaterThan(words.contentSize.height, words.bounds.height)
        // The causes are cut above the buttons, not drawn over them.
        let shown = UIAccessibility.convertToScreenCoordinates(words.bounds, in: words)
        let retry = try await screen.element(.button("Retry"))
        XCTAssertLessThanOrEqual(shown.maxY, retry.frame.minY)
    }

    /// In a sheet the top inset is about none, and the home indicator's is
    /// the larger one.
    @MainActor
    func testALongErrorStaysAboveATallerFootInset() async throws {
        let line = "The playlist could not be saved."
        let screen = try await HostedScreen.viewOnFakeHost(longFailure(line), for: self)
        let root = try XCTUnwrap(screen.window.rootViewController)
        root.additionalSafeAreaInsets.bottom = 34
        try await screen.untilSettled("the alert to clear the foot inset")

        try await assertOnScreen(screen, title: line, buttons: ["Cancel", "Retry"])
    }

    @MainActor
    func testTheLargestTextSizeKeepsTheButtonsOnScreen() async throws {
        let title = "Remove this library?"
        // An iPhone app on a Mac keeps the default text size, so the message
        // is long enough to pass the screen's height at that size too.
        let message = Array(
            repeating: "The music on this iPhone goes, and the other devices keep theirs.",
            count: 30
        )
        .joined(separator: " ")
        let screen = try await HostedScreen.viewOnFakeHost(
            IosAlert(
                Text(verbatim: title),
                message: Text(verbatim: message),
                isPresented: .constant(true),
                buttons: [
                    IosAlertButton(Text(verbatim: "Cancel")),
                    IosAlertButton(Text(verbatim: "Remove"), destructive: true),
                ]
            )
            .dynamicTypeSize(.accessibility5),
            for: self
        )

        try await assertOnScreen(screen, title: title, buttons: ["Cancel", "Remove"])
    }

    /// The words don't fit side by side at the default text size, which an
    /// iPhone app on a Mac keeps.
    @MainActor
    func testButtonsWhoseWordsDoNotFitStack() async throws {
        let (first, second) = try await buttonFrames("Not yet", "I cut off this device")

        XCTAssertLessThanOrEqual(second.maxY, first.minY)
        XCTAssertEqual(second.width, first.width)
    }

    @MainActor
    func testButtonsWhoseWordsFitStaySideBySide() async throws {
        let (first, second) = try await buttonFrames("Cancel", "Remove")

        XCTAssertEqual(second.minY, first.minY)
        XCTAssertLessThanOrEqual(first.maxX, second.minX)
    }

    /// Where the two buttons of an alert that offers `first` and then `second`
    /// show.
    @MainActor
    private func buttonFrames(
        _ first: String,
        _ second: String
    ) async throws -> (CGRect, CGRect) {
        let screen = try await HostedScreen.viewOnFakeHost(
            IosAlert(
                Text(verbatim: "Remove this library?"),
                isPresented: .constant(true),
                buttons: [
                    IosAlertButton(Text(verbatim: first)),
                    IosAlertButton(Text(verbatim: second)),
                ]
            ),
            for: self
        )
        return try await (
            screen.element(.button(first)).frame,
            screen.element(.button(second)).frame
        )
    }

    @MainActor
    func testAnAlertThatFitsDoesNotScroll() async throws {
        let title = "The playlist could not be saved."
        let screen = try await HostedScreen.viewOnFakeHost(
            IosAlert(
                Text(verbatim: title),
                message: Text(verbatim: "Try again."),
                isPresented: .constant(true),
                buttons: [IosAlertButton(Text(verbatim: "OK"), preferred: true)]
            ),
            for: self
        )

        try await assertOnScreen(screen, title: title, buttons: ["OK"])
        XCTAssertEqual(screen.views(of: UIScrollView.self), [])
    }

    /// An error with more causes than a screen holds, which offers *Retry*.
    private func longFailure(_ line: String) -> FailureAlert {
        let detail = (1...200)
            .map { "cause \($0): the disk refused the write" }
            .joined(separator: "\n")
        return FailureAlert(
            DisplayError(line: line, detail: detail),
            retry: {},
            isPresented: .constant(true)
        )
    }

    /// The alert's title starts and each of its buttons shows whole inside
    /// the safe area.
    @MainActor
    private func assertOnScreen(
        _ screen: HostedScreen,
        title: String,
        buttons: [String]
    ) async throws {
        let view = try XCTUnwrap(screen.window.rootViewController?.view)
        let heading = try await screen.element(.text(title))
        let safe = UIAccessibility.convertToScreenCoordinates(
            view.bounds.inset(by: view.safeAreaInsets),
            in: view
        )
        XCTAssertGreaterThanOrEqual(heading.frame.minY, safe.minY)
        for words in buttons {
            let button = try await screen.element(.button(words))
            XCTAssertTrue(
                safe.contains(button.frame),
                "\(words) at \(button.frame) is outside \(safe)"
            )
        }
    }
}
