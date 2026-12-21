import BaeKit
import BaeKitServices
import BaeKitViews
import FormFields
import SwiftUI

struct MacAlbumArtistField: View {
    @CountsBody(MacAlbumArtistField.self)
    private var countsBody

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
    /// The picker is already visible in a layer supplied by the host.
    var pickerInLayer = false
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
            // frame is the box the person points at, and the box stays while
            // the picker is open.
            .modifier(
                FieldChrome(
                    focused: false,
                    style: .inline,
                    open: isPresented || pickerInLayer
                )
            )
            .contentShape(Rectangle())
        }
        .buttonStyle(.accentPlain)
        .focusable()
        .accessibilityLabel(Text(verbatim: accessibleName))
        .macPopover(isPresented: $isPresented, arrowEdge: .bottom) {
            MacPeoplePicker(
                field: ownField,
                artistSearch: artistSearch,
                onChange: onChange,
                onClose: { isPresented = false }
            )
        }
        .padding(.leading, -FieldChrome.inlineHorizontalPadding)
        .countsLayout(countsBody)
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
