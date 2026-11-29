import BaeKit
import SwiftUI

/// One catalog that describes a release: its name and its page's address.
struct IosRecordLink: Identifiable {
    let name: String
    let address: String

    var id: String { address }
}

/// Every catalog that describes a release, under the header: a wrapped row of
/// tinted buttons, in the order core lists them; a tap runs `open` with the
/// catalog's link.
struct IosRecordLinks: View {
    private let records: [IosRecordLink]
    private let open: (IosRecordLink) -> Void

    init(_ records: [IosRecordLink], open: @escaping (IosRecordLink) -> Void) {
        self.records = records
        self.open = open
    }

    var body: some View {
        FlowLayout(spacing: ThemeSpace.related) {
            ForEach(records) { record in
                IosButton(
                    Text(verbatim: record.name) + Text(verbatim: " ")
                        + Text(Image(systemName: "arrow.up.right")),
                    kind: .tinted
                ) {
                    open(record)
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
