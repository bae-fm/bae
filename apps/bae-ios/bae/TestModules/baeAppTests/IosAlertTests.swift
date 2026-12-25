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
        let detail = (1...200)
            .map { "cause \($0): the disk refused the write" }
            .joined(separator: "\n")
        let screen = try await HostedScreen.viewOnFakeHost(
            FailureAlert(
                DisplayError(line: line, detail: detail),
                retry: {},
                isPresented: .constant(true)
            ),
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

    /// The alert's title starts and each of its buttons shows whole inside
    /// the window's safe area.
    @MainActor
    private func assertOnScreen(
        _ screen: HostedScreen,
        title: String,
        buttons: [String]
    ) async throws {
        let window = screen.window
        let heading = try await screen.element(.text(title))
        let safe = UIAccessibility.convertToScreenCoordinates(
            window.bounds.inset(by: window.safeAreaInsets),
            in: window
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
