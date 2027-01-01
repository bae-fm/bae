import BaeKit
import BaeKitViews
import MacServices
import ReleaseEditing
import SwiftUI

/// One bulk action: its name and how many of
/// the selected folders it applies to. The Import row also holds where the
/// import goes, before its count.
struct MacBulkActionRow: View {
    @CountsBody(MacBulkActionRow.self)
    private var countsBody

    @Environment(\.libraryHome)
    private var home

    let offer: ImportCandidateActionOffer
    /// Reads where an import goes, for the Import row while the library
    /// syncs; `nil` for every other row.
    let importDestination: (() -> BridgeImportDestination)?
    /// Send the destination the person picks.
    let onSelectDestination: (BridgeImportDestination) -> Void
    let action: () -> Void

    private var isConstructive: Bool { offer.isConstructive }

    var body: some View {
        Group {
            if let readDestination = importDestination {
                let importDestination = readDestination()
                // The row's button imports and the destination menu beside it
                // picks where, as two controls: a menu inside a button would
                // make the whole row read as a pop-up.
                HStack(spacing: ImportBulkActionRowMetrics.spacing) {
                    Button(action: action) {
                        name(takesRowWidth: false)
                    }
                    .buttonStyle(.accentPlain)
                    .modifier(
                        NamedByLabelAndCount(
                            offer: offer,
                            destination: importDestination.title(home: home)
                        )
                    )
                    // The board's button holds only the name, and a spacer of its own
                    // pushes the destination menu and the count to the right.
                    Spacer(minLength: 0)
                    MacImportDestination(
                        destination: importDestination,
                        select: onSelectDestination
                    )
                    count
                }
                .modifier(BulkRowSurface(isPressed: false))
            }
            else {
                Button(action: action) {
                    HStack(spacing: ImportBulkActionRowMetrics.spacing) {
                        name(takesRowWidth: true)
                        count
                    }
                }
                .buttonStyle(MacBulkActionRowButtonStyle().accentFocus())
                .modifier(
                    NamedByLabelAndCount(offer: offer, destination: nil)
                )
            }
        }
        .countsLayout(countsBody)
    }

    /// The action's name. In a row that is one button, the name takes the
    /// row's width.
    private func name(takesRowWidth: Bool) -> some View {
        Text(verbatim: offer.action.label)
            .themeText(isConstructive ? .strong : .body)
            .foregroundStyle(
                isConstructive ? Theme.textPrimary : Theme.textSecondary
            )
            .frame(
                maxWidth: takesRowWidth ? .infinity : nil,
                alignment: .leading
            )
    }

    private var count: some View {
        StatusChip(
            Text(verbatim: offer.applicable.formatted())
                .monospacedDigit(),
            tone: isConstructive ? .accent : .neutral
        )
    }
}

/// Names a row's button for VoiceOver by its action name and its count in
/// one phrase, as the board's button reads, where SwiftUI would join the two
/// with a comma.
private struct NamedByLabelAndCount: ViewModifier {
    let offer: ImportCandidateActionOffer
    /// Where the Import row's import goes, said between its name and its
    /// count.
    let destination: String?

    func body(content: Content) -> some View {
        content
            .accessibilityLabel(name)
    }

    private var name: String {
        let count = offer.applicable.formatted()
        if let destination {
            return String(
                localized:
                    "Bulk action \(offer.action.label) \(destination) \(count)"
            )
        }
        return String(localized: "Bulk action \(offer.action.label) \(count)")
    }
}

/// A full-width row with a hover and press fill; the group clips its corners.
struct MacBulkActionRowButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        Row(configuration: configuration)
    }

    private struct Row: View {
        @CountsBody(Row.self)
        private var countsBody

        let configuration: Configuration

        var body: some View {
            configuration.label
                .modifier(BulkRowSurface(isPressed: configuration.isPressed))
                .countsLayout(countsBody)
        }
    }
}

/// A bulk row's padding and its hover and press fill, with the row dimmed
/// while its action is off.
private struct BulkRowSurface: ViewModifier {
    let isPressed: Bool
    @Environment(\.isEnabled)
    private var isEnabled
    @State
    private var isHovered = false

    func body(content: Content) -> some View {
        content
            .padding(.vertical, ImportBulkActionRowMetrics.vertical)
            .padding(.horizontal, ImportBulkActionRowMetrics.horizontal)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(fill)
            .contentShape(Rectangle())
            .opacity(isEnabled ? 1 : 0.4)
            .onHover { isHovered = $0 }
    }

    private var fill: Color {
        guard isEnabled else { return .clear }
        if isPressed {
            return Theme.pressed
        }
        return isHovered ? Theme.hover : .clear
    }
}
