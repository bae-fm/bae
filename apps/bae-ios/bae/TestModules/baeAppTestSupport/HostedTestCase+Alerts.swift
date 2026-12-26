import BaeKit
import SwiftUI
import UIKit
import XCTest

@testable import IosComponents

extension HostedTestCase {
    /// An alert with three buttons, which stack across its width, shown to a
    /// person whose text size is `size`, and the text sizes it has drawn its
    /// content at.
    @MainActor
    func stackedAlert(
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

    /// The text size of an alert whose only words are `words`, shown to a
    /// person whose text size is `size`.
    @MainActor
    func textSize(
        of words: String,
        lineWidth: CGFloat,
        upTo size: DynamicTypeSize = .accessibility5
    ) -> DynamicTypeSize {
        IosAlertWords.textSize(
            keepingWhole: [
                IosAlertWords(words: RoleWords(text: words, role: .body), lineWidth: lineWidth)
            ],
            upTo: size
        )
    }

    /// The alert's title starts and each of its buttons shows whole inside
    /// the safe area.
    @MainActor
    func assertOnScreen(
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
