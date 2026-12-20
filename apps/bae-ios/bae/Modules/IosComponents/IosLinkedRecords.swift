import BaeKit
import BaeKitViews
import SwiftUI

/// The catalog records a person is linked to, last in the editor: a chip for
/// each record, which opens the record's catalog page, then Link <catalog>…
/// for a catalog the person has no record in yet (a person links at most one
/// record in each catalog), and a line that says a wrong link comes from a
/// release's credit. A linked record cannot be removed here.
public struct IosLinkedRecords: View {
    @CountsBody(IosLinkedRecords.self)
    private var countsBody

    let records: [BridgeLinkedRecord]
    /// The catalogs the person links no record in, which offer Link.
    let unlinked: [BridgeLookupCatalog]
    let open: (BridgeLinkedRecord) -> Void
    /// Opens the search of a catalog to link a record of.
    let link: (BridgeLookupCatalog) -> Void

    public init(
        records: [BridgeLinkedRecord],
        unlinked: [BridgeLookupCatalog],
        open: @escaping (BridgeLinkedRecord) -> Void,
        link: @escaping (BridgeLookupCatalog) -> Void
    ) {
        self.records = records
        self.unlinked = unlinked
        self.open = open
        self.link = link
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            FlowLayout(spacing: ThemeSpace.group, rowSpacing: ThemeSpace.group) {
                ForEach(records, id: \.url) { record in
                    Button {
                        open(record)
                    } label: {
                        chip(record)
                    }
                    .buttonStyle(.plain)
                    .accessibilityRemoveTraits(.isButton)
                    .accessibilityAddTraits(.isLink)
                }
                ForEach(unlinked, id: \.self) { catalog in
                    Button {
                        link(catalog)
                    } label: {
                        Text("Link \(bridgeLookupCatalogName(catalog: catalog))…")
                            .themeText(.body)
                            .foregroundStyle(Theme.accent)
                            .padding(.vertical, ThemeSpace.compact)
                            .contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                }
            }
            Text(
                "A wrong link comes from a release’s credit, to be fixed on Discogs or MusicBrainz."
            )
            .themeText(.detail)
            .foregroundStyle(Theme.textTertiary)
            .multilineTextAlignment(.leading)
            // The line wraps whole where the height runs short.
            .fixedSize(horizontal: false, vertical: true)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .countsLayout(countsBody)
    }

    private func chip(_ record: BridgeLinkedRecord) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: ThemeSpace.compact) {
            Text(verbatim: bridgeLookupCatalogName(catalog: record.catalog))
                .themeText(.heading)
                .foregroundStyle(Theme.textPrimary)
            Text(verbatim: record.recordId)
                .themeText(.detail)
                .foregroundStyle(Theme.textTertiary)
            Text(verbatim: "↗")
                .themeText(.detail)
                .foregroundStyle(Theme.textTertiary)
                .accessibilityHidden(true)
        }
        .padding(.vertical, ThemeSpace.compact)
        .padding(.leading, ThemeSpace.fieldInset)
        .padding(.trailing, ThemeSpace.related)
        .background(Theme.well, in: .rect(cornerRadius: ThemeRadius.chip))
    }
}
