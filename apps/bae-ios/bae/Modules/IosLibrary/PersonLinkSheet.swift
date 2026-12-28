import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The sheet **Link <catalog>…** opens in the editor: a field with the
/// person's name typed in, and under it the artists the catalog lists under
/// that name, each with what the catalog says of it. The search runs again
/// when the person pauses typing. Picking an artist links the person to its
/// record and closes the sheet.
struct PersonLinkSheet: View {
    @CountsBody(PersonLinkSheet.self)
    private var countsBody

    let personId: String
    let catalog: BridgeLookupCatalog

    @Environment(PersonSources.self)
    private var sources
    @Environment(PersonWrites.self)
    private var writes
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.debounceClock)
    private var clock
    @Environment(\.commandCount)
    private var commandCount
    @Environment(\.dismiss)
    private var dismiss

    @State
    private var name: String
    @State
    private var search = AsyncSubscriptionReader<BridgeCatalogSearchState>()
    /// Whether the first search has started, which the field's pause delays
    /// every later one after.
    @State
    private var hasSearched = false

    /// The sheet for the person `personId`, whose name starts the search.
    init(personId: String, personName: String, catalog: BridgeLookupCatalog) {
        self.personId = personId
        self.catalog = catalog
        self._name = State(initialValue: personName)
    }

    var body: some View {
        IosSheet(
            Text("Link \(bridgeLookupCatalogName(catalog: catalog))"),
            end: .cancel,
            height: .ofContent()
        ) {
            IosSection {
                IosList {
                    IosTextField(
                        text: $name,
                        placeholder: Text(verbatim: ""),
                        title: Text("Name")
                    )
                }
            }
            results
        }
        .readTask(id: name) { await startSearch() }
        .onDisappear { search.close() }
        .countsLayout(countsBody)
    }

    /// The list's place: a spinner while the catalog searches, saying that
    /// MusicBrainz is busy while it keeps the search waiting, the artists it
    /// found, or why it found none. A search whose read failed shows nothing
    /// here, since its message says why and no search runs.
    @ViewBuilder
    private var results: some View {
        let catalogName = bridgeLookupCatalogName(catalog: catalog)
        if search.failure == nil {
            switch search.value {
            case .none, .searching(false):
                IosSpinner(Text("Searching \(catalogName)…"))
                    .padding(ThemeSpace.edge)
            case .searching(true):
                IosSpinner(Text(verbatim: .musicBrainzBusy))
                    .padding(ThemeSpace.edge)
            case .found(let matches, _, let discogsPage):
                IosSection {
                    IosList {
                        ForEach(matches, id: \.recordId) { match in
                            IosLibraryRow(
                                title: match.name,
                                subtitle: match.says.line,
                                art: .none
                            ) {
                                link(match)
                            }
                        }
                    }
                }
                if let discogsPage {
                    IosDiscogsDataNotice(page: discogsPage)
                }
            case .needsKey:
                line(Text("Needs a key"))
            case .unreachable:
                line(Text("Cannot be reached"))
            }
        }
    }

    private func line(_ words: Text) -> some View {
        words
            .themeText(.body)
            .foregroundStyle(Theme.textSecondary)
            .padding(ThemeSpace.edge)
            .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func startSearch() async {
        if hasSearched {
            do {
                try await clock.sleep(for: .milliseconds(300))
            }
            catch {
                return
            }
        }
        hasSearched = true
        let (sources, catalog, name) = (sources, catalog, name)
        search.open(
            counting: commandCount,
            { try await sources.searchCatalog(catalog, name) },
            onError: { [messages] in messages.show($0) }
        )
    }

    private func link(_ match: BridgeCatalogArtistMatch) {
        let (personId, catalog, recordId, linkRecord) = (
            personId, catalog, match.recordId, writes.linkRecord
        )
        messages.perform("link person \(personId) to \(recordId)") {
            try await linkRecord(personId, catalog, recordId, nil)
        }
        dismiss()
    }
}
