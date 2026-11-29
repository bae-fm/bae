import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosReleaseFiles`: a cue sheet, a rip log and a PDF.
    static let iosReleaseFilesScenes: [ShotScene] = [
        component("ios.component.release-files.default") {
            IosReleaseFiles([
                IosReleaseFile(name: "Low Tide Hours.cue", kind: "Cue sheet"),
                IosReleaseFile(name: "Low Tide Hours.log", kind: "Rip log"),
                IosReleaseFile(name: "booklet.pdf", kind: "PDF document"),
            ])
        }
    ]
}
