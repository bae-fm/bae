import BaeKit
import BaeKitViews
import SwiftUI

/// Every catalog that describes a release, as a wrapped row of links to each
/// catalog's page, in the order core lists them.
public struct MacRecordLinks: View {
    @CountsBody(MacRecordLinks.self)
    private var countsBody

    let records: [BridgeReleaseRecord]

    public init(
        records: [BridgeReleaseRecord]
    ) {
        self.records = records
    }

    public var body: some View {
        FlowLayout(spacing: 12, rowSpacing: 4) {
            ForEach(records, id: \.catalog) { record in
                ReleaseRecordLink(record: record)
            }
        }
        .accessibilityIdentifier("release-records")
        .countsLayout(countsBody)
    }
}

/// One catalog's name and the way to its page for this release.
private struct ReleaseRecordLink: View {
    @CountsBody(ReleaseRecordLink.self)
    private var countsBody

    let record: BridgeReleaseRecord

    var body: some View {
        Link(destination: record.url) {
            name
        }
        .buttonStyle(.accentPlain)
        .countsLayout(countsBody)
    }

    private var name: some View {
        HStack(spacing: ThemeSpace.inline) {
            Text(verbatim: bridgeCatalogName(catalog: record.catalog))
            Image(systemName: "arrow.up.right")
                .imageScale(.small)
                // The board draws the arrow in a 12 pt square.
                .frame(width: 12, height: 12)
        }
        .themeText(.chip)
        .foregroundStyle(Theme.textSecondary)
        .fixedSize()
        // The accessibility box is the layout box, which includes the arrow's
        // 12 pt square, not the ink of the name and the arrow.
        .contentShape(.accessibility, Rectangle())
    }
}
