import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosNote` under a list of one row, as the preview draws it.
    static let iosNoteScenes: [ShotScene] = [
        component("ios.component.note.under-a-list") {
            VStack(spacing: 0) {
                IosSection {
                    IosList {
                        IosRow(Text("Storage"), press: .opens {})
                    }
                }
                IosNote(Text("Devices that join the library show this name."))
            }
        }
    ]
}
