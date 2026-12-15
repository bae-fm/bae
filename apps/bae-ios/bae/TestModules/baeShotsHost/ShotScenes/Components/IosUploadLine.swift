import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosUploadLine`: queued, and with a missing original.
    static let iosUploadLineScenes: [ShotScene] = [
        component("ios.component.upload-line.queued") {
            IosUploadLine(phase: "Queued to upload", missing: nil)
        },
        component("ios.component.upload-line.missing-original") {
            IosUploadLine(phase: "Queued to upload", missing: "01 Harbor Lights.flac")
        },
    ]
}
