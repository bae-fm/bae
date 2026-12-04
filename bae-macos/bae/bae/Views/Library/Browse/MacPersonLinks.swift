import BaeKit
import SwiftUI

/// The sidebar of a person's page: the person's links, each with its site's
/// mark and name, with no web address and no label over them. Core gives no links when the person
/// keeps none in the language the page shows.
struct MacPersonLinks: View {
    let links: [BridgeWebLink]?
    let open: (BridgeWebLink) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            if let links {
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
                    .foregroundStyle(.tint)
                    .accessibilityAddTraits(.isLink)
                    .lineLimit(1)
            }
        )
    }
}
