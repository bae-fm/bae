import BaeKit
import SwiftUI

/// The sidebar of a person's page: the person's links, each with its site's
/// mark and name and no web address. Core gives no links when the person
/// keeps none in the language the page shows.
struct MacPersonLinks: View {
    let links: [BridgeWebLink]?
    let open: (BridgeWebLink) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            if let links {
                MacItem(lead: { EmptyView() }) {
                    Text("Links")
                        .themeText(.detail)
                        .foregroundStyle(Theme.textTertiary)
                }
                ForEach(links, id: \.url) { link in
                    row(link)
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func row(_ link: BridgeWebLink) -> some View {
        MacItem(
            lead: { SiteMark(kind: SiteMarkKind(site: link.site)) },
            content: {
                Button(link.site.name) { open(link) }
                    .buttonStyle(.accentBorderless)
                    .accessibilityAddTraits(.isLink)
                    .lineLimit(1)
            }
        )
        .padding(.top, ThemeSpace.related)
    }
}
