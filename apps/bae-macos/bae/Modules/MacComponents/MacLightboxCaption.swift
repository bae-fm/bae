import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// The shown picture's name on one line at the lightbox's foot; the strip's
/// source names say where it came from. Under the name is the line for Discogs'
/// data notice, when the lightbox has one.
struct MacLightboxCaption: View {
    @CountsBody(MacLightboxCaption.self)
    private var countsBody

    let label: String
    let discogsLine: LightboxDiscogsLine?

    var body: some View {
        VStack(spacing: ThemeSpace.line) {
            Text(verbatim: label)
                .themeText(.body)
                .foregroundStyle(Theme.onFill)
                .lineLimit(1)
            if let discogsLine {
                MacDiscogsDataNotice(page: discogsLine.page, onStage: true)
            }
        }
        .frame(maxWidth: .infinity)
        .padding(.horizontal, ThemeSpace.section)
        .padding(.vertical, ThemeSpace.related)
        .countsLayout(countsBody)
    }
}
