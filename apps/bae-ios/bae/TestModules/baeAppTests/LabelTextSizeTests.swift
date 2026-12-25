import BaeKit
import BaeKitStore
import SwiftUI
import UIKit
import XCTest

@testable import IosComponents
@testable import baeAppTestSupport

/// A UIKit label that draws a role takes the font SwiftUI draws that role in,
/// and follows a change of the person's text size.
final class LabelTextSizeTests: HostedTestCase {
    @MainActor
    func testTheFollowingTextFollowsTheTextSize() async throws {
        try skipWhereNoTextScales()

        try await assertLabelsFollowTheTextSize(
            IosFollowingText(source: pinProgress(), shown: { $0?.bytesDone }) { done, _ in
                "\(done ?? 0)"
            },
            style: .caption1,
            labels: 1
        )
    }

    @MainActor
    func testTheProgressFollowsTheTextSize() async throws {
        try skipWhereNoTextScales()

        try await assertLabelsFollowTheTextSize(
            IosProgress(message: "Joining the library…"),
            style: .body,
            labels: 1
        )
    }

    @MainActor
    func testThePinningRowFollowsTheTextSize() async throws {
        try skipWhereNoTextScales()

        try await assertLabelsFollowTheTextSize(
            IosPinningRow(
                title: "Northern Lines",
                detail: "10 files",
                state: .active(pinProgress()),
                onCancel: {}
            ),
            style: .caption1,
            labels: 1
        )
    }

    @MainActor
    func testTheSeekBarFollowsTheTextSize() async throws {
        try skipWhereNoTextScales()

        try await assertLabelsFollowTheTextSize(
            IosSeekBar(line: nil, onSeek: { _ in }),
            style: .caption1,
            labels: 2
        )
    }

    /// A pin's progress stream holding half of its bytes.
    @MainActor
    private func pinProgress() -> LatestSource<BridgeDownloadTransferProgress> {
        LatestStream.downloads(
            holding: [
                "": BridgeDownloadTransferProgress(
                    bytesDone: 172_000_000,
                    bytesTotal: 344_000_000,
                    fraction: 0.5,
                    throughputBps: nil
                )
            ]
        )
        .source(for: "")
    }

    /// Shows `view` at the default text size, changes the person's text size
    /// to the largest, and expects each of its `count` labels in the font of
    /// `style` at that size, inside the view that lays it out.
    @MainActor
    private func assertLabelsFollowTheTextSize(
        _ view: some View,
        style: UIFont.TextStyle,
        labels count: Int
    ) async throws {
        let screen = try await HostedScreen.viewOnFakeHost(view, for: self)
        screen.window.traitOverrides.preferredContentSizeCategory = .large
        try await screen.untilSettled("the view at the default text size")

        screen.window.traitOverrides.preferredContentSizeCategory =
            .accessibilityExtraExtraExtraLarge
        try await screen.untilSettled("the view at the largest text size")

        let size =
            UIFont.preferredFont(
                forTextStyle: style,
                compatibleWith: UITraitCollection(
                    preferredContentSizeCategory: .accessibilityExtraExtraExtraLarge
                )
            )
            .pointSize
        let labels = screen.views(of: UILabel.self)
        XCTAssertEqual(labels.map(\.font.pointSize), Array(repeating: size, count: count))
        XCTAssertEqual(
            labels.filter { !($0.superview?.bounds.contains($0.frame) ?? false) },
            []
        )
    }
}
