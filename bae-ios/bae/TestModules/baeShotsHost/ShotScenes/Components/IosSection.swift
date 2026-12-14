import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosSection` around the preview's stand-in: with its title and note, its
    /// title alone, neither, and flush.
    static let iosSectionScenes: [ShotScene] = [
        component("ios.component.section.title-and-note") {
            IosSection(
                Text("Library"),
                note: Text("Where this iPhone keeps the library’s files.")
            ) {
                PreviewSlot("Content")
            }
        },
        component("ios.component.section.title") {
            IosSection(Text("Library")) { PreviewSlot("Content") }
        },
        component("ios.component.section.no-title") {
            IosSection { PreviewSlot("Content") }
        },
        component("ios.component.section.flush") {
            IosSection(Text("Library"), flush: true) { PreviewSlot("Content") }
        },
    ]
}
