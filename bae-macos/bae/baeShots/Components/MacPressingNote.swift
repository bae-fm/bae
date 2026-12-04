import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    static let macPressingNoteScenes: [ShotScene] = [
        component("mac.component.pressing-note.warning", width: 344, height: 40)
        {
            FolderCheckNote(text: "The release lists no tracks.")
        },
        component("mac.component.pressing-note.quiet", width: 344, height: 40) {
            MissingSourceNote(text: "The release lists no tracks.")
        },
    ]
}
