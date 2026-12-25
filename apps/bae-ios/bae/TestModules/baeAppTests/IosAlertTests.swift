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
                title,
                message: message,
                isPresented: .constant(true),
                buttons: [
                    IosAlertButton("Cancel"),
                    IosAlertButton("Remove", destructive: true),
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
    func testALongButtonWordStaysOnOneLineAtTheLargestTextSize() async throws {
        try skipWhereNoTextScales()

        let (screen, _) = try await stackedAlert(
            buttons: ["Възпроизвеждане", "OK", "Cancel"],
            at: .accessibility5
        )

        let long = try await screen.element(.button("Възпроизвеждане")).frame
        let short = try await screen.element(.button("OK")).frame
        XCTAssertEqual(long.height, short.height)
    }

    /// The title's lines are balanced, so they are narrower than the alert
    /// offers, and still as wide as its longest word.
    @MainActor
    func testATitlesLongWordStaysWhole() async throws {
        try skipWhereNoTextScales()

        let title = "Да спре ли възпроизвеждането на Sonos?"
        let (screen, _) = try await stackedAlert(
            title: title,
            buttons: ["Remove", "OK", "Cancel"],
            at: .accessibility1
        )

        let word = UIHostingController(
            rootView: Text(verbatim: "възпроизвеждането")
                .themeText(.heading)
                .dynamicTypeSize(.accessibility1)
        )
        .sizeThatFits(in: CGSize(width: 1000, height: 1000))
        let heading = try await screen.element(.text(title)).frame
        XCTAssertGreaterThanOrEqual(heading.width, word.width)
    }

    @MainActor
    func testShortWordsKeepTheLargestTextSizeInAWiderAlert() async throws {
        let (screen, textSizes) = try await stackedAlert(
            buttons: ["Remove", "OK", "Cancel"],
            at: .accessibility5
        )

        let button = try await screen.element(.button("OK")).frame
        XCTAssertEqual(button.width, 320)
        XCTAssertEqual(textSizes(), [.accessibility5])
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

    /// An alert with three buttons, which stack across its width, shown to a
    /// person whose text size is `size`, and the text sizes it has drawn its
    /// content at.
    @MainActor
    private func stackedAlert(
        title: String = "Remove this library?",
        buttons: [String],
        at size: DynamicTypeSize
    ) async throws -> (HostedScreen, () -> [DynamicTypeSize]) {
        var drawn: [DynamicTypeSize] = []
        let screen = try await HostedScreen.viewOnFakeHost(
            IosAlert(
                title,
                isPresented: .constant(true),
                buttons: buttons.map { IosAlertButton($0) }
            ) {
                TextSizeReader { drawn.append($0) }
            }
            .dynamicTypeSize(size),
            for: self
        )
        return (screen, { drawn })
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
        XCTAssertEqual(screen.views(of: UIScrollView.self), [])
    }

    @MainActor
    func testAWordThatFitsKeepsThePersonsTextSize() throws {
        try skipWhereNoTextScales()

        XCTAssertEqual(textSize(of: "Cancel", lineWidth: 370), .accessibility5)
    }

    /// The word is wider than the line at the three largest sizes.
    @MainActor
    func testAWordTooWideShrinksTheTextToTheLargestSizeItFits() throws {
        try skipWhereNoTextScales()

        XCTAssertEqual(textSize(of: "Възпроизвеждане", lineWidth: 320), .accessibility2)
    }

    @MainActor
    func testAWordTooWideAtEachAccessibilitySizeDoesNotShrinkTheText() throws {
        try skipWhereNoTextScales()

        let name = String(repeating: "Speaker", count: 6)

        XCTAssertEqual(textSize(of: name, lineWidth: 288), .accessibility5)
    }

    @MainActor
    func testATextSizeBelowTheAccessibilitySizesStays() {
        XCTAssertEqual(
            textSize(of: "Възпроизвеждане", lineWidth: 100, upTo: .xxxLarge),
            .xxxLarge
        )
    }

    /// Japanese breaks between its words, which each fit.
    @MainActor
    func testAJapaneseSentenceKeepsThePersonsTextSize() throws {
        try skipWhereNoTextScales()

        XCTAssertEqual(
            textSize(of: "このライブラリをこのiPhoneから削除しますか？", lineWidth: 288),
            .accessibility5
        )
    }

    /// A Korean word breaks only at a space, though the system's tokenizer
    /// splits it in two.
    @MainActor
    func testAKoreanWordStaysWhole() throws {
        try skipWhereNoTextScales()

        XCTAssertLessThan(
            textSize(of: "연결하시겠습니까", lineWidth: 288),
            .accessibility5
        )
    }

    /// The text size of an alert whose only words are `words`, shown to a
    /// person whose text size is `size`.
    @MainActor
    private func textSize(
        of words: String,
        lineWidth: CGFloat,
        upTo size: DynamicTypeSize = .accessibility5
    ) -> DynamicTypeSize {
        IosAlertWords.textSize(
            keepingWhole: [IosAlertWords(text: words, role: .body, lineWidth: lineWidth)],
            upTo: size
        )
    }

    /// Skips a test that reads text larger than the default size's, which an
    /// iPhone app on a Mac does not scale.
    private func skipWhereNoTextScales() throws {
        try XCTSkipIf(
            ProcessInfo.processInfo.isiOSAppOnMac,
            "An iPhone app on a Mac scales no text."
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

/// Tells `read` the text size it is drawn at, at first and on each change.
private struct TextSizeReader: View {
    let read: (DynamicTypeSize) -> Void

    @Environment(\.dynamicTypeSize)
    private var size

    var body: some View {
        Color.clear
            .frame(height: 0)
            .onChange(of: size, initial: true) { _, size in read(size) }
    }
}
