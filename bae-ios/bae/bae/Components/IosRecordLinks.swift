import BaeKit
import SwiftUI

/// One catalog that describes a release: its name and its page.
struct IosRecordLink: Identifiable {
    let name: String
    let url: URL

    var id: URL { url }
}

/// Every catalog that describes a release, under the header: a wrapped row of
/// tinted buttons, in the order core lists them, each opening the catalog's
/// page in the browser.
struct IosRecordLinks: View {
    private let records: [IosRecordLink]

    @Environment(\.openURL)
    private var openURL

    init(_ records: [IosRecordLink]) {
        self.records = records
    }

    var body: some View {
        FlowLayout(spacing: ThemeSpace.related) {
            ForEach(records) { record in
                IosButton(
                    Text(verbatim: record.name) + Text(verbatim: " ")
                        + Text(Image(systemName: "arrow.up.right")),
                    kind: .tinted
                ) {
                    openURL(record.url)
                }
                .accessibilityLabel(Text(verbatim: record.name))
                .accessibilityAddTraits(.isLink)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.group)
    }
}
