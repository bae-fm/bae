import BaeKit
import SwiftUI

/// Every catalog that describes a release, under the header: a wrapped row of
/// tinted buttons, each named for its catalog, in the order core lists them;
/// a tap runs `open` with the catalog's record.
struct IosRecordLinks: View {
    private let records: [BridgeReleaseRecord]
    private let open: (BridgeReleaseRecord) -> Void

    init(_ records: [BridgeReleaseRecord], open: @escaping (BridgeReleaseRecord) -> Void) {
        self.records = records
        self.open = open
    }

    var body: some View {
        FlowLayout(spacing: ThemeSpace.related) {
            ForEach(records, id: \.url) { record in
                let name = bridgeCatalogName(catalog: record.catalog)
                IosButton(
                    Text(verbatim: name) + Text(verbatim: " ")
                        + Text(Image(systemName: "arrow.up.right")),
                    kind: .tinted
                ) {
                    open(record)
                }
                .accessibilityLabel(Text(verbatim: name))
                .accessibilityAddTraits(.isLink)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.group)
    }
}
