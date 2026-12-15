import BaeKit
import BaeKitViews
import SwiftUI

/// One link to a site: the site's mark, its name, a key that tells it from
/// the page's other links, and what a click does.
public struct MacSiteLink {
    let mark: SiteMarkKind
    let name: String
    let id: String
    let open: () -> Void

    public init(
        mark: SiteMarkKind,
        name: String,
        id: String,
        open: @escaping () -> Void
    ) {
        self.mark = mark
        self.name = name
        self.id = id
        self.open = open
    }
}

/// A page's links to other sites, one row for each: the site's mark with its
/// edge on the column's edge, then the site's name in the accent, the rows
/// `ThemeSpace.inline` apart. The list has no label, address or arrow, and
/// draws nothing for no links.
public struct MacSiteLinks: View {
    @CountsBody(MacSiteLinks.self)
    private var countsBody

    let links: [MacSiteLink]

    public init(
        links: [MacSiteLink]
    ) {
        self.links = links
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            ForEach(links, id: \.id) { link in
                MacItem(startLead: true) {
                    SiteMark(kind: link.mark)
                } content: {
                    MacLinkText(
                        text: link.name,
                        tint: Theme.accent,
                        action: link.open
                    )
                    .themeText(.body)
                }
            }
        }
        .countsLayout(countsBody)
    }
}
