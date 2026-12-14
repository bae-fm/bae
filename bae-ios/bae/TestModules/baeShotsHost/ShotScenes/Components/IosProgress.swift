import BaeKit
import BaeKitStore
import SwiftUI
import UIKit

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosProgress`: a step that counts nothing, and one 45% done.
    static let iosProgressScenes: [ShotScene] = [
        ShotScene(id: "ios.component.progress.length-unknown", frame: .component) {
            progress(fraction: nil)
        },
        ShotScene(id: "ios.component.progress.length-known", frame: .component) {
            progress(fraction: 0.45)
        },
    ]

    /// The bar of a library's open, filled to `fraction`, drawn once it
    /// shows the step its stream holds.
    private static func progress(fraction: Double?) -> ShotStage {
        let steps = LatestStream.openProgress(
            holding: BridgeOpenProgress(
                step: .rebuilding,
                key: "core.library.open_step.rebuilding",
                done: 45,
                total: 100,
                fraction: 0.45
            )
        )
        return ShotStage(
            IosProgress(
                steps: steps.only,
                title: { _ in "Joining the library…" },
                fraction: { _ in fraction }
            )
            .padding(ThemeSpace.edge),
            isDrawn: { $0.showsLabel }
        )
    }
}

extension UIView {
    /// Whether a label in this view shows words.
    fileprivate var showsLabel: Bool {
        if let label = self as? UILabel, !isHidden, label.text?.isEmpty == false {
            return true
        }
        return !isHidden && subviews.contains { $0.showsLabel }
    }
}
