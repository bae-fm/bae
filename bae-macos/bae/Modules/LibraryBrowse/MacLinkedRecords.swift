import AppKit
import BaeKit
import BaeKitViews
import MacServices
import OSLog
import SwiftUI

/// The catalog records a person is linked to, last in the editor under
/// Linked to: a chip for each record with its catalog's name and id, which
/// opens the record's catalog page, and a line that says a wrong link comes
/// from a release's credit. A linked record cannot be removed here.
struct MacLinkedRecords: View {
    @CountsBody(MacLinkedRecords.self)
    private var countsBody

    let records: [BridgeLinkedRecord]
    /// The catalogs the person links no record in, which offer Link.
    let unlinked: [BridgeLookupCatalog]
    let onLink: (BridgeLookupCatalog) -> Void

    @Environment(UiStore.self)
    private var uiStore
    @Environment(BugReports.self)
    private var bugReports

    private let logger = Logger.bae("MacLinkedRecords")

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            HStack(spacing: ThemeSpace.related) {
                ForEach(records, id: \.url) { record in
                    Button {
                        open(record)
                    } label: {
                        chip(record)
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel(
                        Text(
                            verbatim:
                                "\(bridgeLookupCatalogName(catalog: record.catalog)) \(record.recordId)"
                        )
                    )
                    .accessibilityAddTraits(.isLink)
                    .accessibilityRemoveTraits(.isButton)
                }
                ForEach(unlinked, id: \.self) { catalog in
                    Button {
                        onLink(catalog)
                    } label: {
                        Text(
                            "Link \(bridgeLookupCatalogName(catalog: catalog))…"
                        )
                        .themeText(.detail)
                        .foregroundStyle(Theme.accent)
                    }
                    .buttonStyle(.plain)
                    .padding(.leading, ThemeSpace.inline)
                }
            }
            Text(
                "A wrong link comes from a release’s credit, to be fixed on Discogs or MusicBrainz."
            )
            .themeText(.detail)
            .foregroundStyle(Theme.textTertiary)
        }
        .countsLayout(countsBody)
    }

    private func chip(_ record: BridgeLinkedRecord) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: ThemeSpace.compact) {
            Text(verbatim: bridgeLookupCatalogName(catalog: record.catalog))
                .themeText(.detail)
                .fontWeight(ThemeText.rowTitle.weight)
            Text(verbatim: record.recordId)
                .themeText(.detail)
                .foregroundStyle(Theme.textTertiary)
            Text(verbatim: "↗")
                .themeText(.detail)
                .foregroundStyle(Theme.textTertiary)
                .accessibilityHidden(true)
        }
        .padding(.leading, ThemeSpace.fieldInset)
        .padding(.trailing, ThemeSpace.related)
        .padding(.vertical, ThemeSpace.compact)
        .background(
            Theme.well,
            in: RoundedRectangle(cornerRadius: ThemeRadius.chip)
        )
    }

    private func open(_ record: BridgeLinkedRecord) {
        CoreAddress.open(
            record.url,
            operation: "open a person's linked record",
            reporting: (logger, bugReports),
            showFailure: { uiStore.showError($0) },
            using: { NSWorkspace.shared.open($0) }
        )
    }
}
