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
    @CountsBody(MacCatalogSources.self)
    private var countsBody

    @Environment(Importer.self)
    private var importer
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    let catalog: BridgeLookupCatalog
    /// The catalog's two sources, in the stored order.
    let settings: [BridgeLookupCatalogSetting]
    /// Whether discogs.com has a key that works, which its note says.
    let keySaved: Bool
    /// Takes the value the person turns a source's switch to.
    let turn: @MainActor (BridgeLookupCatalogSetting, Bool) -> Void

    /// The source the person moved first, while its write runs.
    @State
    private var held: HeldWhileWriting<BridgeCatalogService>?
    var body: some View {
        MacSection {
            ForEach(shown, id: \.service) { setting in
                row(setting)
            }
        } header: {
            Text(verbatim: bridgeLookupCatalogName(catalog: catalog))
        } footer: {
            MacLinkedText(MacCatalogWords.besideItsMirror(catalog))
        }
        .countsLayout(countsBody)
    }

    /// The sources as drawn.
    private var shown: [BridgeLookupCatalogSetting] {
        guard let held else { return settings }
        return settings.filter { $0.service == held.value }
            + settings.filter { $0.service != held.value }
    }

    private func row(_ setting: BridgeLookupCatalogSetting) -> some View {
        let isOn = setting.availability != .off
        return MacGripRow(
            title: title(setting.service),
            note: note(setting.service, isOn: isOn),
            list: bridgeLookupCatalogName(catalog: catalog),
            isOn: isOn,
            canChange: setting.canChange,
            set: { turn(setting, $0) },
            move: { move(setting.service, towards: $0) },
            drag: { drag(setting.service) }
        ) {
            if catalog == .discogs, setting.service == .official, isOn {
                DiscogsKeySection()
            }
        }
        // The rows of the other sources take the drop of this one, above
        // the first row and below the last.
        .modifier(
            MacSourceDropRow(
                types: shown.filter { $0.service != setting.service }
                    .map { dragType($0.service) },
                edge: setting.service == shown.first?.service
                    ? .top : .bottom,
                dropped: swap
            )
        )
    }

    private func title(_ service: BridgeCatalogService) -> String {
        switch (catalog, service) {
        case (_, .mirror): String(localized: "bae mirror")
        case (.musicBrainz, .official): "musicbrainz.org"
        case (.discogs, .official): "discogs.com"
        }
    }

    private func note(_ service: BridgeCatalogService, isOn: Bool)
        -> LocalizedStringKey
    {
        switch (catalog, service) {
        case (.musicBrainz, .mirror): "Updated twice a week."
        case (.discogs, .mirror): "Updated once a month."
        case (.musicBrainz, .official):
            "Has the newest releases, but can be slow."
        case (.discogs, .official):
            isOn && keySaved
                ? "Has the newest releases, and pictures. Key saved."
                : "Has the newest releases, and pictures."
        }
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
        guard let second = shown.last?.service else { return }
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

    /// The type a drag of this catalog's `service` carries, which names both,
    /// so that a row knows what is over it and takes no other list's row.
    private func dragType(_ service: BridgeCatalogService) -> UTType {
        MacSourceDrag.type(catalog: catalog, service: service)
    }

    private func drag(_ service: BridgeCatalogService) -> NSItemProvider {
        let provider = NSItemProvider()
        provider.registerDataRepresentation(
            forTypeIdentifier: dragType(service).identifier,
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
