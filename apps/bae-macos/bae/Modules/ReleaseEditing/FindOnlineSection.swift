import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// The one status glyph a section header carries, open or collapsed.
enum FindOnlineSectionGlyph: Equatable {
    /// Nothing to report: nothing has run yet, or it ran and found
    /// matches, which are the section's own content.
    case none
    /// Waiting on the identification queue for a run.
    case queued
    /// A lookup is under way.
    case working
    /// Done, and nothing matched.
    case empty
    /// A lookup failed.
    case failed
    /// Nothing to run.
    case nothing

    /// What identification has to say about itself; nothing until core's
    /// runtime read answers.
    init(identifyState: IdentifyState?, hasGroups: Bool) {
        switch identifyState {
        case .idle, nil:
            self = .none
        case .queued:
            self = .queued
        case .triangulating:
            self = .working
        case .found:
            self = hasGroups ? .none : .empty
        case .notFoundAnywhere:
            self = .empty
        case .manualOnly:
            self = .nothing
        case .error:
            self = .failed
        case .failed:
            self = .failed
        }
    }

    /// Whether the section has nothing to show, which dims it when collapsed.
    var isVacant: Bool {
        switch self {
        case .empty, .nothing: true
        case .none, .queued, .working, .failed: false
        }
    }
}

/// A section's header: its open-or-closed chevron, name, and status glyph.
/// Clicking a collapsed header opens that section.
struct FindOnlineSectionHeader: View, Equatable {
    @CountsBody(FindOnlineSectionHeader.self)
    private var countsBody

    let section: FindOnlineSection
    let isOpen: Bool
    let glyph: FindOnlineSectionGlyph
    let onOpen: () -> Void

    @State
    private var isHovered = false

    /// Whether the header shows what `other` shows. Opening a section always
    /// opens this header's section of the pane's candidate, and the pane
    /// starts anew for each candidate (`MacImportIdentify.buildSearchPane`'s
    /// `.id(key)`), so two headers of the same values act alike, and SwiftUI
    /// can skip the body of a header whose values stay when the pane runs its
    /// own.
    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.section == rhs.section && lhs.isOpen == rhs.isOpen
            && lhs.glyph == rhs.glyph
    }

    private var dimmed: Bool {
        !isOpen && glyph.isVacant
    }

    var body: some View {
        // The status glyph lies over the header's end as an element of its
        // own, since a button's label would hide it from VoiceOver. It takes
        // no clicks, which reach the button under it.
        ZStack(alignment: .trailing) {
            // The open section's header is not a control: clicking it changes
            // nothing, and it stays fully drawn rather than dimming as
            // disabled.
            Button(action: { if !isOpen { onOpen() } }) {
                HStack(spacing: ThemeSpace.compact) {
                    Image(
                        systemName: isOpen ? "chevron.down" : "chevron.forward"
                    )
                    .themeIcon(.badge)
                    .foregroundStyle(Theme.textTertiary)
                    .frame(width: ThemeIcon.badge.size)
                    MacEyebrow(section == .automatic ? "Automatic" : "Search")
                    Spacer(minLength: ThemeSpace.related)
                }
                .padding(.horizontal, ThemeSpace.group)
                .frame(height: 32)
                .background(
                    isHovered && !isOpen ? Theme.hover : Color.clear
                )
                .contentShape(Rectangle())
            }
            .buttonStyle(.accentPlain)
            .onHover { isHovered = $0 }
            .accessibilityLabel(
                section == .automatic
                    ? Text("Automatic") : Text("Search")
            )
            .accessibilityAddTraits(isOpen ? [.isSelected] : [])
            // The header is read before its glyph, as the board lists them.
            .accessibilitySortPriority(1)
            FindOnlineSectionGlyphView(glyph: glyph)
                .padding(.trailing, ThemeSpace.group)
                .allowsHitTesting(false)
        }
        .opacity(dimmed ? 0.55 : 1)
        // The sort priority orders the header and its glyph among
        // themselves only.
        .accessibilityElement(children: .contain)
        .countsLayout(countsBody)
    }
}

/// The status glyph, at least a small glyph's square so the header holds still
/// as it changes.
struct FindOnlineSectionGlyphView: View {
    @CountsBody(FindOnlineSectionGlyphView.self)
    private var countsBody

    let glyph: FindOnlineSectionGlyph

    var body: some View {
        ZStack {
            switch glyph {
            case .none:
                EmptyView()
            case .queued:
                Image(systemName: "clock")
                    .themeIcon(.small)
                    .foregroundStyle(Theme.textSecondary)
                    .accessibilityLabel(Text("Queued"))
            case .working:
                MacSpinner.glyph
            case .empty:
                // The count is no element of its own, as the board draws it.
                StatusChip(verbatim: 0.formatted())
                    .accessibilityHidden(true)
            case .failed:
                StatusGlyph(.warning, name: Text("Failed"))
                    .themeIcon(.small)
            case .nothing:
                IdentifierDash()
                    .accessibilityElement()
                    .accessibilityLabel(Text("Nothing to run"))
                    .accessibilityAddTraits(.isImage)
            }
        }
        .frame(
            minWidth: ThemeIcon.small.size,
            minHeight: ThemeIcon.small.size
        )
        .countsLayout(countsBody)
    }
}
