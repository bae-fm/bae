import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    /// `MacAlbumSketch`, one shot for each row of its preview.
    public static let macAlbumSketchScenes: [ShotScene] = [
        component("mac.component.album-sketch.less", height: 60) {
            MacAlbumSketch(level: .less)
        },
        component("mac.component.album-sketch.more", height: 60) {
            MacAlbumSketch(level: .more)
        },
    ]
}
