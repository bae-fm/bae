import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FormFields
import MacComponents
import MacServices
import SwiftUI

/// The sheet **Link <catalog>…** opens in the editor: a field that holds the
/// person's name, the artists the catalog lists under it, and Link, which
/// links the person to the one picked.
struct MacLibraryPersonLink: View {
    @CountsBody(MacLibraryPersonLink.self)
    private var countsBody

    let personId: String
    let catalog: BridgeLookupCatalog
    let onClose: () -> Void

    @Environment(PersonSources.self)
    private var sources
    @Environment(PersonWrites.self)
    private var writes
    @Environment(\.commandCount)
    private var commandCount
    @Environment(UiStore.self)
    private var uiStore
    @State
    private var name: String
    @State
    private var search = AsyncSubscriptionReader<BridgeCatalogSearchState>()
    /// The match the person clicked, until the search starts again.
    @State
    private var pickedId: String?
    @State
    private var linking: Task<Void, Never>?

    /// The sheet for the person `personId`, whose name starts the search.
    init(
        personId: String,
        personName: String,
        catalog: BridgeLookupCatalog,
        onClose: @escaping () -> Void
    ) {
        self.personId = personId
        self.catalog = catalog
        self.onClose = onClose
        _name = State(initialValue: personName)
    }

    var body: some View {
        MacSheet(
            title: Text("Link \(bridgeLookupCatalogName(catalog: catalog))"),
            width: 480
        ) {
            VStack(
                alignment: .leading,
                spacing: ThemeSpace.related + ThemeSpace.line
            ) {
                FieldColumn {
                    MacTextField("Name", labelHidden: true) {
                        BoxedField(placeholder: "Name", text: $name)
                            .onFieldSubmit(startSearch)
                    }
                }
                ScrollView {
                    results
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
        .readTask { startSearch() }
        .onDisappear {
            search.close()
            linking?.cancel()
        }
        .countsLayout(countsBody)
    }

    /// The list's place: a spinner while the catalog searches, the artists it
    /// found, or why it found none.
    @ViewBuilder
    private var results: some View {
        switch search.value {
        case .none, .searching:
            MacSpinner()
        case .found(let matches, _):
            MacCatalogMatches(
                matches: matches,
                selectedId: Binding(
                    get: { selectedId },
                    set: { pickedId = $0 }
                )
            )
        case .needsKey:
            Text("Needs a key")
                .themeText(.body)
                .foregroundStyle(Theme.textSecondary)
        case .unreachable:
            Text("Cannot be reached")
                .themeText(.body)
                .foregroundStyle(Theme.textSecondary)
        }
    }

    /// The match Link links: the one the person clicked, or the one core
    /// selects before they pick.
    private var selectedId: String? {
        guard case .found(_, let selected) = search.value else { return nil }
        return pickedId ?? selected
    }

    private func startSearch() {
        pickedId = nil
        let (sources, catalog, name) = (sources, catalog, name)
        search.open(
            counting: commandCount,
            { try await sources.searchCatalog(catalog, name) },
            onError: { [uiStore] in uiStore.showError($0) }
        )
    }

    private func link() {
        guard let recordId = selectedId else { return }
        let (writes, personId, catalog, uiStore, onClose) = (
            writes, personId, catalog, uiStore, onClose
        )
        linking = UnansweredCommand.task(counting: commandCount) {
            do {
                try await writes.linkRecord(personId, catalog, recordId)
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
