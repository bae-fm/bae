import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI
import UniformTypeIdentifiers

/// One catalog's section of Import settings: our mirror of it and its own
/// service, in the order bae asks them, each with a grip that reorders them and
/// a switch, discogs.com's key under it while it is on, and what the catalog is
/// under the box. The person's new order shows while its write runs; a write
/// that fails puts the rows back.
struct MacCatalogSources: View {
    /// Takes the value the person turns a source's switch to.
    typealias Turn =
        @MainActor (BridgeLookupCatalog, BridgeCatalogSource, Bool) -> Void

    @CountsBody(MacCatalogSources.self)
    private var countsBody

    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Importer.self)
    private var importer
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    let catalog: BridgeLookupCatalog
    let turn: LatestAction<Turn>

    /// The source the person moved first, while its write runs.
    @State
    private var held: HeldWhileWriting<BridgeCatalogService>?
    /// The rows' actions keep their identity, so that a row whose source
    /// stays as it was is left as it is.
    @State
    private var actions = LatestActionSlot<MacSourceActions>()

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        let actions = actions.keep(
            MacSourceActions(
                turn: { turn.run(catalog, $0, $1) },
                move: move,
                swap: swap
            )
        )
        // The section takes values that compare, so that a write's answer
        // that draws nothing new leaves it and its box as they are.
        MacSection {
            MacSourceRows(
                catalog: catalog,
                sources: shown,
                keySaved: keySaved,
                actions: actions
            )
        } header: {
            Text(verbatim: bridgeLookupCatalogName(catalog: catalog))
        } footer: {
            MacCatalogFooter(catalog: catalog)
        }
    }

    /// The catalog's sources, in the stored order.
    private var sources: [BridgeCatalogSource] {
        guard
            let list = configStore.config.lookupCatalogs.first(where: {
                $0.catalog == catalog
            })
        else {
            preconditionFailure("the config lists each catalog")
        }
        return list.sources
    }

    /// Whether discogs.com has a key that works, which its note says.
    private var keySaved: Bool {
        configStore.config.discogsTokenStatus == .valid
    }

    /// The sources as drawn.
    private var shown: [BridgeCatalogSource] {
        guard let held else { return sources }
        return sources.filter { $0.service == held.value }
            + sources.filter { $0.service != held.value }
    }

    /// Moves the source one place towards `edge`; the source already at that
    /// end stays.
    private func move(
        _ service: BridgeCatalogService,
        towards edge: VerticalEdge
    ) {
        let end = edge == .top ? shown.first : shown.last
        if end?.service != service {
            swap()
        }
    }

    /// Puts the second source first.
    private func swap() {
        guard let second = shown.last?.service else {
            preconditionFailure("a listed catalog has sources")
        }
        HeldWhileWriting.start(&held, holding: second)
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await importer.setMetadataSourceFirst(catalog, second)
            }
            catch {
                uiStore.showError(error)
            }
            HeldWhileWriting.end(&held)
        }
    }
}

/// What a source's row asks of its catalog's list.
private struct MacSourceActions {
    let turn: @MainActor (BridgeCatalogSource, Bool) -> Void
    let move: @MainActor (BridgeCatalogService, VerticalEdge) -> Void
    let swap: @MainActor () -> Void
}

/// The rows of one catalog's sources, in the order drawn.
private struct MacSourceRows: View {
    @CountsBody(MacSourceRows.self)
    private var countsBody

    let catalog: BridgeLookupCatalog
    let sources: [BridgeCatalogSource]
    let keySaved: Bool
    let actions: LatestAction<MacSourceActions>

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        ForEach(sources, id: \.service) { source in
            MacSourceRow(
                catalog: catalog,
                source: source,
                others: sources.map(\.service)
                    .filter { $0 != source.service },
                edge: source.service == sources.first?.service ? .top : .bottom,
                keySaved: keySaved && catalog == .discogs
                    && source.service == .official,
                actions: actions
            )
        }
    }
}

/// What a catalog is, under its list.
private struct MacCatalogFooter: View {
    @CountsBody(MacCatalogFooter.self)
    private var countsBody

    let catalog: BridgeLookupCatalog

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacLinkedText(MacCatalogWords.besideItsMirror(catalog))
    }
}

/// The row of one source, which takes a drop of the catalog's other source,
/// with discogs.com's key under it while it is on.
private struct MacSourceRow: View {
    @CountsBody(MacSourceRow.self)
    private var countsBody

    let catalog: BridgeLookupCatalog
    let source: BridgeCatalogSource
    /// The catalog's other sources, whose drop the row takes.
    let others: [BridgeCatalogService]
    /// Where a dropped row would go: above the first row, below the last.
    let edge: VerticalEdge
    /// Whether the note says that a key is saved.
    let keySaved: Bool
    let actions: LatestAction<MacSourceActions>

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        let isOn = source.availability != .off
        MacGripRow(
            title: title,
            note: note,
            list: bridgeLookupCatalogName(catalog: catalog),
            isOn: isOn,
            canChange: source.canChange,
            set: { actions.run.turn(source, $0) },
            move: { actions.run.move(source.service, $0) },
            drag: { drag() }
        ) {
            if catalog == .discogs, source.service == .official, isOn {
                DiscogsKeySection()
            }
        }
        .modifier(
            MacSourceDropRow(
                types: others.map {
                    MacSourceDrag.type(catalog: catalog, service: $0)
                },
                edge: edge,
                dropped: { actions.run.swap() }
            )
        )
    }

    private var title: String {
        switch (catalog, source.service) {
        case (_, .mirror): String(localized: "bae mirror")
        case (.musicBrainz, .official): "musicbrainz.org"
        case (.discogs, .official): "discogs.com"
        }
    }

    private var note: LocalizedStringKey {
        switch (catalog, source.service) {
        case (.musicBrainz, .mirror): "Updated twice a week."
        case (.discogs, .mirror): "Updated once a month."
        case (.musicBrainz, .official):
            "Has the newest releases, but can be slow."
        case (.discogs, .official):
            keySaved
                ? "Has the newest releases, and pictures. Key saved."
                : "Has the newest releases, and pictures."
        }
    }

    /// What a drag of the row carries, which names its catalog and source.
    private func drag() -> NSItemProvider {
        let provider = NSItemProvider()
        provider.registerDataRepresentation(
            forTypeIdentifier:
                MacSourceDrag.type(
                    catalog: catalog,
                    service: source.service
                )
                .identifier,
            visibility: .ownProcess
        ) { completion in
            completion(Data(), nil)
            return nil
        }
        return provider
    }
}

/// What a drag of a source's row carries.
enum MacSourceDrag {
    static func type(
        catalog: BridgeLookupCatalog,
        service: BridgeCatalogService
    ) -> UTType {
        let catalogName =
            switch catalog {
            case .musicBrainz: "musicbrainz"
            case .discogs: "discogs"
            }
        let serviceName =
            switch service {
            case .mirror: "mirror"
            case .official: "official"
            }
        return UTType(
            exportedAs:
                "fm.bae.desktop.catalog-source.\(catalogName).\(serviceName)"
        )
    }
}

/// A row that takes the drop of one of `types`, with a line at `edge` while a
/// drag of one is over it. The line's state is here, so that a drag over the
/// row draws the line alone.
private struct MacSourceDropRow: ViewModifier {
    @CountsBody(MacSourceDropRow.self)
    private var countsBody

    let types: [UTType]
    /// Where the dragged row would go.
    let edge: VerticalEdge
    let dropped: () -> Void

    @State
    private var isOver = false

    func body(content: Content) -> some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        content
            .onDrop(
                of: types,
                delegate: MacSourceDrop(
                    over: { isOver = $0 },
                    dropped: dropped
                )
            )
            .overlay(alignment: edge == .top ? .top : .bottom) {
                if isOver {
                    MacQueueInsertLine()
                        .offset(y: edge == .top ? -1 : 1)
                }
            }
    }
}

/// A drag of a list's other source over a row: letting go moves it here.
private struct MacSourceDrop: DropDelegate {
    /// Whether the drag is over the row.
    let over: (Bool) -> Void
    let dropped: () -> Void

    func dropEntered(info _: DropInfo) {
        over(true)
    }

    func dropUpdated(info _: DropInfo) -> DropProposal? {
        DropProposal(operation: .move)
    }

    func dropExited(info _: DropInfo) {
        over(false)
    }

    func performDrop(info _: DropInfo) -> Bool {
        over(false)
        dropped()
        return true
    }
}
