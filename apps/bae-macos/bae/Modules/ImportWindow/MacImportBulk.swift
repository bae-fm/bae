import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI

/// What a selection of several folders can be told to do: one card, centered in
/// the pane, whose rows are the actions the selection offers.
struct MacImportBulk: View {
    @CountsBody(MacImportBulk.self)
    private var countsBody

    @Environment(ImportSelection.self)
    private var selection
    @Environment(ConfigStore.self)
    private var configStore
    /// Send the import destination the person picks.
    let onSelectDestination: (BridgeImportDestination) -> Void
    /// Run one of the selection's actions; the caller confirms any that
    /// replaces the person's choices.
    let onPerform: (ImportCandidateActionOffer) -> Void

    var body: some View {
        // A scroll view gives its content no height, so the room as tall as
        // the scroll view is the minimum: short content centers and tall
        // content scrolls. The scroll view's own layout gives that height, so
        // a resize runs no body.
        ScrollView {
            ZStack {
                Color.clear.containerRelativeFrame(.vertical)
                column
                    .frame(width: MacImportSeveral.width)
                    .frame(maxWidth: .infinity)
            }
        }
        // The pane's own top inset, which the board's pane keeps above the
        // card it centers.
        .padding(.top, ThemeSpace.section)
        .countsLayout(countsBody)
    }

    private var column: some View {
        VStack(spacing: ThemeSpace.group) {
            MacImportSeveral(
                selectedCount: Int(selection.summary.count),
                offers: ImportCandidateActionOffer.selection(
                    selection.summary
                ),
                isRunning: selection.isRunning,
                showsStorageChoices: configStore.choosesImportDestination,
                importDestination: { configStore.config.importDestination },
                onSelectDestination: onSelectDestination,
                onPerform: onPerform
            )
            if let running = selection.running {
                HStack(alignment: .bottom, spacing: ThemeSpace.group) {
                    if case .overRows(let action, let progress) = running {
                        SelectionActionProgressLine(
                            action: action,
                            progress: progress
                        )
                        // The label and its bar read together, then Cancel,
                        // though Cancel sits level with the label.
                        .accessibilityElement(children: .contain)
                    }
                    MacButton("Cancel") { selection.cancel() }
                }
                // Cancel is at the card's right edge, with or without a
                // progress line beside it.
                .frame(maxWidth: .infinity, alignment: .trailing)
            }
        }
    }
}

/// The selection's actions as one card: the selected count, then the actions
/// in groups, each with how many selected folders it applies to.
struct MacImportSeveral: View {
    @CountsBody(MacImportSeveral.self)
    private var countsBody

    /// The width the pane centers the card at.
    static let width: CGFloat = 440
    /// The inset from the card's edge to its content.
    static let padding = ThemeSpace.section

    let selectedCount: Int
    let offers: [ImportCandidateActionOffer]
    let isRunning: Bool
    /// Whether the library syncs, which is what gives Import its
    /// destination choice.
    let showsStorageChoices: Bool
    /// Reads where an import goes; the Import row reads it, so a new
    /// destination redraws only that row.
    let importDestination: () -> BridgeImportDestination
    /// Send the destination the person picks.
    let onSelectDestination: (BridgeImportDestination) -> Void
    let onPerform: (ImportCandidateActionOffer) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            VStack(alignment: .leading, spacing: ThemeSpace.group) {
                Text("\(selectedCount) selected")
                    .themeText(.title)
                Text("Each action applies only to eligible selected folders.")
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
            }
            // At the card's leading edge when no action list widens it.
            .frame(maxWidth: .infinity, alignment: .leading)
            groupedList
        }
        .padding(Self.padding)
        .frame(width: Self.width)
        .card()
        .countsLayout(countsBody)
    }

    private var groupedList: some View {
        VStack(spacing: 0) {
            ForEach(parts) { part in
                switch part {
                case .divider:
                    MacDivider()
                case .title(let title, _):
                    MacEyebrow(title)
                        .padding(.top, ThemeSpace.related)
                        .padding(
                            .horizontal,
                            ImportBulkActionRowMetrics.horizontal
                        )
                        .padding(.bottom, ThemeSpace.line)
                        .frame(maxWidth: .infinity, alignment: .leading)
                case .row(let offer):
                    MacBulkActionRow(
                        offer: offer,
                        importDestination: offer.action == .import
                            && showsStorageChoices ? importDestination : nil,
                        onSelectDestination: onSelectDestination
                    ) {
                        // The keys and a screen reader press a row that the
                        // pointer can't.
                        if !isRunning { onPerform(offer) }
                    }
                    // A running action leaves the rows as they are, and takes
                    // no second one.
                    .allowsHitTesting(!isRunning)
                    .keepsPopUpMenusClosed(isRunning)
                    .disabled(!offer.enabled)
                }
            }
        }
        .background(Theme.hover)
        .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.card))
        .overlay {
            RoundedRectangle(cornerRadius: ThemeRadius.card)
                .strokeBorder(Theme.hairline, lineWidth: 1)
        }
    }

    /// The card's parts from top to bottom: a row for each offer in the order
    /// core sends them, and before an offer whose group differs from the
    /// previous offer's, the divider and the group's title.
    private var parts: [CardPart] {
        let previousGroups = [nil] + offers.map(\.group)
        return zip(offers, previousGroups)
            .flatMap { offer, previous in
                var parts: [CardPart] = []
                if offer.group != previous {
                    if previous != nil {
                        parts.append(.divider(above: offer.group))
                    }
                    if let title = offer.group.title {
                        parts.append(.title(title, of: offer.group))
                    }
                }
                parts.append(.row(offer))
                return parts
            }
    }
}

/// One part of the card of a selection of several folders.
private enum CardPart: Identifiable {
    case divider(above: BridgeCandidateActionGroup)
    case title(LocalizedStringKey, of: BridgeCandidateActionGroup)
    case row(ImportCandidateActionOffer)

    /// A divider and a title go by their group, so they stay while the group's
    /// actions change. A row goes by its action.
    enum Identity: Hashable {
        case divider(BridgeCandidateActionGroup)
        case title(BridgeCandidateActionGroup)
        case row(BridgeCandidateAction)
    }

    var id: Identity {
        switch self {
        case .divider(let group): .divider(group)
        case .title(_, let group): .title(group)
        case .row(let offer): .row(offer.id)
        }
    }
}

extension ImportCandidateActionOffer {
    /// Whether the action gets folders into the library; its row gets the
    /// accent and a heavier name.
    var isConstructive: Bool { action == .import || action == .combine }
}

extension BridgeCandidateActionGroup {
    /// The label above the group on the card; placement and folder have none,
    /// since their rows say what they do.
    var title: LocalizedStringKey? {
        switch self {
        case .importing: "Import"
        case .metadata: "Metadata"
        case .placement, .folder: nil
        }
    }
}

/// The rows' geometry, shared by the rows themselves and the group titles.
enum ImportBulkActionRowMetrics {
    static let horizontal = ThemeSpace.group
    static let vertical = ThemeSpace.related
    static let spacing = ThemeSpace.group
}
