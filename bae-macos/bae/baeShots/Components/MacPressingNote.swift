import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    public static let macPressingNoteScenes: [ShotScene] = [
        component("mac.component.pressing-note.warning", width: 344, height: 40)
        {
            MacPressingNote(text: "The release lists no tracks.", warning: true)
        },
        component("mac.component.pressing-note.quiet", width: 344, height: 40) {
            MacPressingNote(text: "The release lists no tracks.")
        },
    ]
}
