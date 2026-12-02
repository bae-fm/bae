import BaeKit
import SwiftUI

/// One link to a site: the site's mark, its name and the address it opens.
struct MacSiteLink {
    let mark: SiteMarkKind
    let name: String
    let url: URL
}

/// A page's links to other sites, one row for each: the site's mark with its
/// edge on the column's edge, then the site's name in the accent. The list has
/// no label, address or arrow, and draws nothing for no links.
struct MacSiteLinks: View {
    let links: [MacSiteLink]

    @Environment(\.openURL)
    private var openURL

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.row) {
            ForEach(links, id: \.url) { link in
                MacItem(startLead: true) {
                    SiteMark(kind: link.mark)
                } content: {
                    MacLinkText(text: link.name, tint: Theme.accent) {
                        openURL(link.url)
                    }
                    .themeText(.body)
                }
            }
        }
    }
}
