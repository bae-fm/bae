import BaeKit
import SwiftUI
import XCTest

@testable import IosComponents
@testable import baeAppTestSupport

/// An alert at the larger text sizes keeps its buttons on screen and its words
/// whole.
final class IosAlertTextSizeTests: HostedTestCase {
    @MainActor
    func testTheLargestTextSizeKeepsTheButtonsOnScreen() async throws {
        let title = "Remove this library?"
        // The message is taller than the screen, so the words scroll.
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

    @MainActor
    func testALongButtonWordStaysOnOneLineAtTheLargestTextSize() async throws {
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
        let title = "Да спре ли възпроизвеждането на Sonos?"
        let (screen, _) = try await stackedAlert(
            title: title,
            buttons: ["Remove", "OK", "Cancel"],
            at: .accessibility1
        )

        let word = wordWidth("възпроизвеждането", role: .heading, at: .accessibility1)
        let heading = try await screen.element(.text(title)).frame
        XCTAssertGreaterThanOrEqual(heading.width, word)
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
    func testAWordThatFitsKeepsThePersonsTextSize() throws {
        XCTAssertEqual(textSize(of: "Cancel", lineWidth: 370), .accessibility5)
    }

    /// The word is wider than the line at the three largest sizes.
    @MainActor
    func testAWordTooWideShrinksTheTextToTheLargestSizeItFits() throws {
        XCTAssertEqual(textSize(of: "Възпроизвеждане", lineWidth: 320), .accessibility2)
    }

    @MainActor
    func testAWordTooWideAtEachAccessibilitySizeDoesNotShrinkTheText() throws {
        let name = String(repeating: "Speaker", count: 6)

        XCTAssertEqual(textSize(of: name, lineWidth: 288), .accessibility5)
    }

    /// Japanese breaks between its words, which each fit.
    @MainActor
    func testAJapaneseSentenceKeepsThePersonsTextSize() throws {
        XCTAssertEqual(
            textSize(of: "このライブラリをこのiPhoneから削除しますか？", lineWidth: 288),
            .accessibility5
        )
    }

    /// A Korean word breaks only at a space, though the system's tokenizer
    /// splits it in two.
    @MainActor
    func testAKoreanWordStaysWhole() throws {
        XCTAssertLessThan(
            textSize(of: "연결하시겠습니까", lineWidth: 288),
            .accessibility5
        )
    }
}
