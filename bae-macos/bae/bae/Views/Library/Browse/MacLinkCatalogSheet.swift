import BaeKit
import SwiftUI

/// The sheet **Link <catalog>…** opens in the editor: a field that holds the
/// person's name, the artists the catalog lists under it, and Link, which
/// links the person to the one picked.
struct MacLinkCatalogSheet: View {
    let artistId: String
    let catalog: BridgeLookupCatalog
    let onClose: () -> Void

    @Environment(PersonSources.self)
    private var sources
    @Environment(PersonWrites.self)
    private var writes
    @Environment(UiStore.self)
    private var uiStore
    @State
    private var name: String
    @State
    private var matches: [BridgeCatalogArtistMatch] = []
    @State
    private var selectedId: String?
    @State
    private var searching: Task<Void, Never>?
    @State
    private var linking: Task<Void, Never>?

    /// The sheet for the person `artistId`, whose name starts the search.
    init(
        artistId: String,
        personName: String,
        catalog: BridgeLookupCatalog,
        onClose: @escaping () -> Void
    ) {
        self.artistId = artistId
        self.catalog = catalog
        self.onClose = onClose
        _name = State(initialValue: personName)
    }

    var body: some View {
        MacSheet(
            title: Text("Link \\(bridgeLookupCatalogName(catalog: catalog))"),
            width: 480
        ) {
            VStack(alignment: .leading, spacing: ThemeSpace.related) {
                FieldColumn {
                    MacTextField("Name", labelHidden: true) {
                        BoxedField(placeholder: "Name", text: $name)
                            .onSubmit(search)
                    }
                }
                ScrollView {
                    MacCatalogMatches(
                        matches: matches,
                        selectedId: $selectedId
                    )
                }
                .frame(maxHeight: 260)
            }
        } footer: {
            MacSheetFooter {
                MacButton("Cancel", action: onClose)
                    .keyboardShortcut(.cancelAction)
                MacButton("Link", kind: .primary, action: link)
                    .keyboardShortcut(.defaultAction)
                    .disabled(selectedId == nil || linking != nil)
            }
        }
        .task { search() }
        .onDisappear {
            searching?.cancel()
            linking?.cancel()
        }
    }

    private func search() {
        searching?.cancel()
        let (sources, catalog, name, uiStore) = (
            sources, catalog, name, uiStore
        )
        searching = Task { @MainActor in
            do {
                matches = try await sources.searchCatalog(catalog, name)
                selectedId = nil
            }
            catch is CancellationError {
                return
            }
            catch {
                uiStore.showError(error)
            }
        }
    }

    private func link() {
        guard let recordId = selectedId else { return }
        let (writes, artistId, catalog, uiStore, onClose) = (
            writes, artistId, catalog, uiStore, onClose
        )
        linking = Task { @MainActor in
            do {
                try await writes.linkRecord(artistId, catalog, recordId)
                try Task.checkCancellation()
                onClose()
            }
            catch is CancellationError {
                return
            }
            catch {
                linking = nil
                uiStore.showError(error)
            }
        }
    }
}
