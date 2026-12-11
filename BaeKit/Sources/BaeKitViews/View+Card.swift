import BaeKit
import SwiftUI

extension View {
    /// Sets the content on a card: the surface, rounded, with no edge, as the
    /// design system's box is; an elevated card floats over other content with
    /// a shadow.
    public func card(elevated: Bool = false) -> some View {
        let face = RoundedRectangle(cornerRadius: ThemeRadius.card)
        return clipShape(face)
            .background {
                if elevated {
                    ShadowedFace(
                        cornerRadius: ThemeRadius.card,
                        blur: ThemeSpace.group,
                        offset: ThemeSpace.compact
                    )
                }
                else {
                    face.fill(Theme.surface)
                }
            }
    }
}
