import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosAlbumGrid` of three tiles, the third starting a second line.
    static let iosAlbumGridScenes: [ShotScene] = [
        pictured("ios.component.album-grid.default") {
            IosAlbumGrid {
                ForEach(0..<3, id: \.self) { _ in
                    IosAlbumTile(
                        title: "Low Tide Hours",
                        line: "Mara Quill",
                        cover: picture("Low Tide Hours")
                    ) {}
                }
            }
        }
    ]
}
