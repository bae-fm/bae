import BaeKit
import SwiftUI

/// The panel's frame as it looks in one environment: its fill, its border
/// and its corners.
struct MacAlbumPanelFrame: Equatable {
    let fill: CGColor
    let border: CGColor
    let borderWidth: CGFloat
    let cornerRadius: CGFloat

    init(in environment: EnvironmentValues) {
        fill =
            Theme.surfaceElevated.resolve(in: environment)
            .resolve(in: environment).cgColor
        border = Theme.hairline.resolve(in: environment).cgColor
        borderWidth = 1
        cornerRadius = ThemeRadius.panel
    }
}

/// The frame of a panel that does not draw its own.
struct MacAlbumPanelFrameKey: PreferenceKey {
    static let defaultValue: MacAlbumPanelFrame? = nil

    static func reduce(
        value: inout MacAlbumPanelFrame?,
        nextValue: () -> MacAlbumPanelFrame?
    ) {
        value = nextValue() ?? value
    }
}
