import BaeKit
import SwiftUI

struct MacAlbumArtistField: View {
    /// How wide the closed field draws: its value's width on a header line, the
    /// full column in a table.
    enum Width {
        case value
        case column
    }

    /// What the field shows: its own credits, each with its badge, and the
    /// whole field's badge, as core's read found them; the album's artists,
    /// which a track takes; or its placeholder, while it names no artist.
    let artist: BridgeTrackArtistDisplay
    let placeholder: String
    var width: Width = .value
    var onUseAlbumArtists: (() -> Void)?
    /// Opens the live artist search the open field reads while it is open.
    let artistSearch: ArtistSearchOpener
    let onChange: ([BridgeCredited]) -> Void

    @State
    private var isPresented = false

    /// The credits the field names itself, which its editor changes; `nil`
    /// while it names none.
    private var ownField: BridgeArtistField? {
        switch artist {
        case .own(let field): field
        case .albumArtist, .empty: nil
        }
    }

    var body: some View {
        Button {
            isPresented = true
        } label: {
            HStack(spacing: ThemeSpace.compact) {
                fieldValue
                if width == .column {
                    Spacer(minLength: 0)
                }
            }
            // The field's fill and edge, as an inline field's: the button's
            // frame is the box the person points at.
            .modifier(FieldChrome(focused: false, style: .inline))
            .contentShape(Rectangle())
        }
        .buttonStyle(.accentPlain)
        .focusable()
        .accessibilityLabel(Text(verbatim: accessibleName))
        .macPopover(isPresented: $isPresented, arrowEdge: .bottom) {
            MacPeoplePicker(
                field: ownField,
                artistSearch: artistSearch,
                onChange: change,
                onClose: { isPresented = false }
            )
        }
        .padding(.leading, -FieldChrome.inlineHorizontalPadding)
    }

    /// A change of the field's credits: a track's own field with none left
    /// takes the album's artists again.
    private func change(_ credits: [BridgeCredited]) {
        if credits.isEmpty, let onUseAlbumArtists {
            onUseAlbumArtists()
        }
        else {
            onChange(credits)
        }
    }

    /// What assistive technology calls the field: the words it shows, its
    /// names then their badge.
    private var accessibleName: String {
        switch artist {
        case .albumArtist:
            return String(localized: "Album artist")
        case .empty:
            return placeholder
        case .own(let field):
            guard let summary = ArtistAssignmentsSummary(field: field)
            else { return placeholder }
            guard let badge = summary.identityBadge else {
                return summary.names
            }
            return String(
                localized: "album-artist-field.name",
                defaultValue: "\(summary.names) \(badge.label)",
                comment:
                    "The album artist button's spoken name: %1$@ is the artist names, %2$@ the badge beside them"
            )
        }
    }

    @ViewBuilder
    private var fieldValue: some View {
        switch artist {
        case .albumArtist:
            Text("Album artist").foregroundStyle(Theme.textTertiary)
        case .empty:
            placeholderText
        case .own(let field):
            if let summary = ArtistAssignmentsSummary(field: field) {
                HStack(spacing: ThemeSpace.inline) {
                    Text(summary.names)
                        .cutLine(.prose)
                    if let badge = summary.identityBadge {
                        StatusChip(verbatim: badge.label, tone: badge.tone)
                            .fixedSize()
                    }
                }
            }
            else {
                placeholderText
            }
        }
    }

    private var placeholderText: some View {
        Text(placeholder).foregroundStyle(Theme.textTertiary)
    }
}
