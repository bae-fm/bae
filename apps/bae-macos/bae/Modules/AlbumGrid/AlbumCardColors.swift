import BaeKit
import SwiftUI

/// The colours the grid's album cards draw in, resolved in the environment
/// the grid is drawn in: its light or dark appearance, tone and accent.
struct AlbumCardColors: Equatable {
    let page: CGColor
    let missingArt: CGColor
    let accent: CGColor
    let accentSoft: CGColor
    let shadow: CGColor
    let title: CGColor
    let artistLine: CGColor
    let year: CGColor

    init(in environment: EnvironmentValues) {
        func resolved(_ color: Color) -> CGColor {
            color.resolve(in: environment).cgColor
        }
        page = resolved(Theme.background.resolve(in: environment))
        missingArt = resolved(Theme.missingArt.resolve(in: environment))
        accent = resolved(Theme.accent)
        accentSoft = resolved(Theme.accentSoft)
        shadow = resolved(Theme.shadow)
        title = resolved(Theme.textPrimary)
        artistLine = resolved(Theme.textSecondary)
        year = resolved(Theme.textTertiary)
    }
}
