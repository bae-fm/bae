import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `MergePreview`, the merge sheet's preview of two people and the page
    /// they become, as wide as the screen. The preview's other rows draw the
    /// Mac's and Android's forms.
    static let mergePreviewScenes: [ShotScene] = [
        pictured("ios.component.merge-preview.inset") {
            MergePreview(preview: mergePreview(), keptName: "Mara Quill")
        }
    ]
}
