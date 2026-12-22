import BaeKit
import BaeKitViews
import SwiftUI

/// The shown picture's name on one line at the lightbox's foot; the strip's
/// source names say where it came from.
struct MacLightboxCaption: View {
    @CountsBody(MacLightboxCaption.self)
    private var countsBody

    let label: String

    var body: some View {
        Text(verbatim: label)
            .themeText(.body)
            .foregroundStyle(Theme.onFill)
            .lineLimit(1)
            .frame(maxWidth: .infinity)
            .padding(.horizontal, ThemeSpace.section)
            .padding(.vertical, ThemeSpace.related)
            .countsLayout(countsBody)
    }
}
