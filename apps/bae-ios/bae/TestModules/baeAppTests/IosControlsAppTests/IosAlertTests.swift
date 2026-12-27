import BaeKit
import SwiftUI
import UIKit
import XCTest

@testable import IosComponents
@testable import baeAppTestSupport

final class IosAlertTests: HostedTestCase {
    private let saveFailure = "The playlist could not be saved."

    @MainActor
    func testALongErrorKeepsTheButtonsOnScreen() async throws {
        let screen = try await HostedScreen.viewOnFakeHost(longFailure(), for: self)

        try await assertOnScreen(screen, title: saveFailure, buttons: ["Cancel", "Retry"])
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
        let screen = try await HostedScreen.viewOnFakeHost(longFailure(), for: self)
        let root = try XCTUnwrap(screen.window.rootViewController)
        root.additionalSafeAreaInsets.bottom = 34
        try await screen.untilSettled("the alert to clear the foot inset")

        try await assertOnScreen(screen, title: saveFailure, buttons: ["Cancel", "Retry"])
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
                "Remove this library?",
                isPresented: .constant(true),
                buttons: [
                    IosAlertButton(first),
                    IosAlertButton(second),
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
    func testAnAlertAtTheDefaultTextSizeKeepsItsWidth() async throws {
        let (screen, textSizes) = try await stackedAlert(
            buttons: ["Remove", "OK", "Cancel"],
            at: .large
        )

        let button = try await screen.element(.button("OK")).frame
        XCTAssertEqual(button.width, 270)
        XCTAssertEqual(textSizes(), [.large])
    }

    @MainActor
    func testAnAlertThatFitsDoesNotScroll() async throws {
        let screen = try await HostedScreen.viewOnFakeHost(
            IosAlert(
                saveFailure,
                message: "Try again.",
                isPresented: .constant(true),
                buttons: [IosAlertButton("OK", preferred: true)]
            ),
            for: self
        )

        try await assertOnScreen(screen, title: saveFailure, buttons: ["OK"])
        let words = try XCTUnwrap(screen.views(of: UIScrollView.self).first)
        XCTAssertLessThanOrEqual(words.contentSize.height, words.bounds.height)
    }

    @MainActor
    func testATextSizeBelowTheAccessibilitySizesStays() {
        XCTAssertEqual(
            textSize(of: "Възпроизвеждане", lineWidth: 100, upTo: .xxxLarge),
            .xxxLarge
        )
    }

    /// An error with more causes than a screen holds, which offers *Retry*.
    @MainActor
    private func longFailure() -> FailureAlert {
        let detail = (1...200)
            .map { "cause \($0): the disk refused the write" }
            .joined(separator: "\n")
        return FailureAlert(
            DisplayError(line: saveFailure, detail: detail),
            retry: {},
            isPresented: .constant(true)
        )
    }
}
