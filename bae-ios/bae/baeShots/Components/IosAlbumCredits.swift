import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosAlbumCredits`: three credits.
    static let iosAlbumCreditsScenes: [ShotScene] = [
        component("ios.component.album-credits.default") {
            IosAlbumCredits([
                IosAlbumCredit(role: "Producer", names: "Ines Varga"),
                IosAlbumCredit(role: "Engineer", names: "Pell Marsh"),
                IosAlbumCredit(role: "Arranger", names: "Ada Lindqvist"),
            ])
        }
    ]
}
