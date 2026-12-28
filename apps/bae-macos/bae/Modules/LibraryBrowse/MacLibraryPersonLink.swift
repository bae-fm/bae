import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FormFields
import MacComponents
import MacServices
import SwiftUI

/// Which catalog's Link sheet is open over the editor. The sheet's buttons
/// close it through this and read nothing of it, so neither its closing nor
/// the editor's new records run them.
@MainActor
@Observable
final class PersonLinkPresentation {
    private(set) var catalog: BridgeLookupCatalog?

    func open(_ catalog: BridgeLookupCatalog) {
        self.catalog = catalog
    }

    func close() {
        catalog = nil
    }
}

/// Whether the sheet's link runs: Link turns off while it does, and Return in
/// the name field starts no search then.
@MainActor
@Observable
private final class PersonLinkWrite {
    private(set) var running = false

    func begin() {
        running = true
    }

    /// The write failed, so the sheet takes another link.
    func failed() {
        running = false
    }
}

/// The sheet **Link <catalog>…** opens in the editor: a field that holds the
/// person's name, the artists the catalog lists under it, and Link, which
/// links the person to the one picked.
struct MacLibraryPersonLink: View {
    @CountsBody(MacLibraryPersonLink.self)
    private var countsBody

    let personId: String
    let catalog: BridgeLookupCatalog
    let presentation: PersonLinkPresentation

    @Environment(PersonSources.self)
    private var sources
    @Environment(\.commandCount)
    private var commandCount
    @Environment(UiStore.self)
    private var uiStore
    @State
    private var name: String
    @State
    private var search = AsyncSubscriptionReader<BridgeCatalogSearchState>()
    @State
    private var write = PersonLinkWrite()
    /// The match the person clicked, until the search starts again.
    @State
    private var pickedId: String?

    /// The sheet for the person `personId`, whose name starts the search.
    init(
        personId: String,
        personName: String,
        catalog: BridgeLookupCatalog,
        presentation: PersonLinkPresentation
    ) {
        self.personId = personId
        self.catalog = catalog
        self.presentation = presentation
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
                            .onFieldSubmit {
                                if !write.running { startSearch() }
                            }
                    }
                }
                ScrollView {
                    results
                }
                .frame(maxHeight: 260)
                if let discogsPage {
                    MacDiscogsDataNotice(page: discogsPage)
                }
            }
        } footer: {
            MacSheetFooter {
                PersonLinkCancel(presentation: presentation)
                PersonLinkSubmit(
                    personId: personId,
                    catalog: catalog,
                    preselectedId: preselectedId,
                    pickedId: $pickedId,
                    presentation: presentation,
                    write: write
                )
            }
        }
        .readTask { startSearch() }
        .onDisappear { search.close() }
        .countsLayout(countsBody)
    }

    /// The list's place: a spinner while the catalog searches, saying that
    /// MusicBrainz is busy while it keeps the search waiting, the artists it
    /// found, or why it found none. A search whose read failed shows nothing
    /// here, since its alert says why and no search runs.
    @ViewBuilder
    private var results: some View {
        if search.failure == nil {
            switch search.value {
            case .none, .searching(false):
                MacSpinner()
            case .searching(true):
                MusicBrainzBusyLine()
            case .found(let matches, _, _):
                MacCatalogMatches(
                    matches: matches,
                    preselectedId: preselectedId,
                    pickedId: $pickedId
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
    }

    /// The match core selects before the person picks one: `nil` until the
    /// search finds an artist.
    private var preselectedId: String? {
        guard case .found(_, let selected, _) = search.value else { return nil }
        return selected
    }

    /// The page the data notice under Discogs' matches opens.
    private var discogsPage: URL? {
        guard case .found(_, _, let page) = search.value else { return nil }
        return page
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
}

/// Cancel, which closes the sheet. It takes no closure from the sheet, so a
/// search's answer runs no view of it.
private struct PersonLinkCancel: View {
    @CountsBody(PersonLinkCancel.self)
    private var countsBody

    let presentation: PersonLinkPresentation

    var body: some View {
        MacButton("Cancel") { presentation.close() }
            .keyboardShortcut(.cancelAction)
            .countsLayout(countsBody)
    }
}

/// Link, on once the search finds an artist and off while its write runs. It
/// makes the write and is the one view that reads whether it runs, so the
/// write's start or failure runs no view of the sheet around it. It reads the
/// pick at the click, so a pick runs no view of Link.
private struct PersonLinkSubmit: View {
    @CountsBody(PersonLinkSubmit.self)
    private var countsBody

    let personId: String
    let catalog: BridgeLookupCatalog
    /// What Link links before the person picks; `nil` until the search finds
    /// an artist.
    let preselectedId: String?
    @Binding
    var pickedId: String?
    let presentation: PersonLinkPresentation
    let write: PersonLinkWrite

    @Environment(PersonWrites.self)
    private var writes
    @Environment(\.commandCount)
    private var commandCount
    @Environment(UiStore.self)
    private var uiStore

    var body: some View {
        MacButton("Link", kind: .primary, action: link)
            .keyboardShortcut(.defaultAction)
            .disabled(preselectedId == nil || write.running)
            .countsLayout(countsBody)
    }

    private func link() {
        guard let recordId = pickedId ?? preselectedId else { return }
        let (writes, personId, catalog) = (writes, personId, catalog)
        let (uiStore, presentation, write) = (uiStore, presentation, write)
        write.begin()
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await writes.linkRecord(personId, catalog, recordId)
                presentation.close()
            }
            catch {
                write.failed()
                uiStore.showError(error)
            }
        }
    }
}
