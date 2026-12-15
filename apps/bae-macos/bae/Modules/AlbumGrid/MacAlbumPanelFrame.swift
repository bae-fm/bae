import BaeKit
import SwiftUI

/// The panel's frame as it looks in one environment: its fill, its border
/// and its corners.
public struct MacAlbumPanelFrame: Equatable, Sendable {
    public let fill: CGColor
    public let border: CGColor
    public let borderWidth: CGFloat
    public let cornerRadius: CGFloat

    public init(in environment: EnvironmentValues) {
        fill =
            Theme.surfaceElevated.resolve(in: environment)
            .resolve(in: environment).cgColor
        border = Theme.hairline.resolve(in: environment).cgColor
        borderWidth = 1
        cornerRadius = ThemeRadius.panel
    }
}

/// The frame of a panel that does not draw its own.
public struct MacAlbumPanelFrameKey: PreferenceKey {
    public static let defaultValue: MacAlbumPanelFrame? = nil

    public static func reduce(
        value: inout MacAlbumPanelFrame?,
        nextValue: () -> MacAlbumPanelFrame?
    ) {
        value = nextValue() ?? value
    }
}
