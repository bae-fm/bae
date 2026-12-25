import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacNote`, a loose paragraph between boxes.
    public static var macNoteScenes: [ShotScene] {
        [
            component("mac.component.note.default", page: true, height: 72) {
                MacNote(
                    "A shared folder is required to invite people to the library."
                )
                .frame(width: 380, alignment: .leading)
            }
        ]
    }
}
