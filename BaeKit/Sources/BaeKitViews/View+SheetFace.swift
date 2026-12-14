import BaeKit
import SwiftUI

/// The shadow of the face every Mac sheet shares, the board's
/// `0 10px 30px`: a blur of 30 and 10 points down.
enum SheetFaceMetrics {
    static let shadowBlur: CGFloat = 30
    static let shadowOffset: CGFloat = 10
}

extension View {
    /// The face of what bae draws over a window: the raised colour, the
    /// panel's corners and a shadow below, with no edge. `MacSidePause` and
    /// the app's `MacModal` draw it. The face and its shadow
    /// are rasterized together, because a macOS window reverses the vertical
    /// offset of a layer shadow (`ShadowedFace`).
    public func sheetFace() -> some View {
        clipShape(RoundedRectangle(cornerRadius: ThemeRadius.panel))
            .background {
                ShadowedFace(
                    cornerRadius: ThemeRadius.panel,
                    blur: SheetFaceMetrics.shadowBlur,
                    offset: SheetFaceMetrics.shadowOffset
                )
            }
    }
}
