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

    @Environment(UiStore.self)
    private var uiStore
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
            ArtistAssignmentsEditor(
                field: ownField,
                onUseAlbumArtists: onUseAlbumArtists,
                artistSearch: artistSearch,
                onChange: onChange,
                onViewArtist: { artistId in
                    isPresented = false
                    uiStore.navigateToArtist(artistId)
                }
            )
            .frame(width: 320)
            .padding(ThemeSpace.group)
        }
        .padding(.leading, -FieldChrome.inlineHorizontalPadding)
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

/// The open artist field: the artists assigned, the search box, and the
/// library artists the search finds. The search is its own live query, open
/// while the field is.
private struct ArtistAssignmentsEditor: View {
    /// The tallest the found artists' list draws before it scrolls.
    static let resultsHeight: CGFloat = 280

    let field: BridgeArtistField?
    let onUseAlbumArtists: (() -> Void)?
    let artistSearch: ArtistSearchOpener
    let onChange: ([BridgeCredited]) -> Void
    /// Show a library artist's page, closing the field.
    let onViewArtist: (String) -> Void

    @State
    private var query = ""
    @State
    private var search: ArtistSearchResults?

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            if let onUseAlbumArtists {
                MacButton(
                    "Album artist",
                    kind: .borderless,
                    action: onUseAlbumArtists
                )
            }
            ForEach(Array(credits.enumerated()), id: \.offset) {
                index,
                credit in
                VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                    HStack(spacing: ThemeSpace.related) {
                        ArtistAssignmentLabel(
                            assignment: credit.credited.artist,
                            standing: credit.standing
                        )
                        Spacer(minLength: 0)
                        Button {
                            var next = assignments
                            next.remove(at: index)
                            onChange(next)
                        } label: {
                            Image(systemName: "xmark")
                        }
                        .buttonStyle(.accentBorderless)
                        .accessibilityLabel(Text("Remove"))
                    }
                    if case .new(let suggested) = credit.standing,
                        !suggested.isEmpty
                    {
                        suggestedList(suggested, replacing: index)
                    }
                }
            }
            HStack(spacing: ThemeSpace.related) {
                BoxedField(placeholder: "Search", text: $query)
                    .onSubmit(addTypedArtist)
                MacButton("Add", action: addTypedArtist)
                    .disabled(trimmedQuery.isEmpty)
            }
            if let error = search?.error {
                MacNotice(error: error)
            }
            if let list = search?.list {
                foundArtists(list)
            }
        }
        .onChange(of: query) { search?.search(query) }
        .task {
            let opened = ArtistSearchResults(open: artistSearch)
            search = opened
            await Task.untilCancelled()
            opened.close()
        }
    }

    /// Each assigned artist with its badge, in the field's order.
    private var credits: [BridgeStandingCredit] { field?.credits ?? [] }

    /// The field's credits, which each edit changes and hands back whole.
    private var assignments: [BridgeCredited] { credits.map(\.credited) }

    /// What the search finds, each row holding the page it sits in.
    private func foundArtists(_ list: ArtistSearchList) -> some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: ThemeSpace.related) {
                ForEach(0..<list.positionCount, id: \.self) { index in
                    ArtistSearchResultRow(
                        result: list.row(at: index),
                        onPick: { picked in
                            onChange(assignments + [picked])
                            query = ""
                        },
                        onViewArtist: onViewArtist
                    )
                    .task(id: RowLoadID(epoch: list.loadEpoch, index: index)) {
                        await list.holdPage(containing: index)
                    }
                }
            }
        }
        .frame(maxHeight: Self.resultsHeight)
    }

    /// The library artists that go by a new credit's name; picking one
    /// replaces the credit.
    private func suggestedList(
        _ suggested: [BridgeExistingArtist],
        replacing index: Int
    ) -> some View {
        VStack(alignment: .leading, spacing: ThemeSpace.line) {
            Text("Suggested")
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
            ForEach(suggested, id: \.artistId) { artist in
                Button {
                    var next = assignments
                    next[index] = BridgeCredited(
                        artist: .picked(artist: artist, creditName: nil),
                        join: next[index].join
                    )
                    onChange(next)
                } label: {
                    ArtistSearchResultLabel(artist: artist)
                }
                .buttonStyle(.accentPlain)
            }
        }
        .padding(.leading, ThemeSpace.group)
    }

    private var trimmedQuery: String {
        query.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private func addTypedArtist() {
        guard !trimmedQuery.isEmpty else { return }
        onChange(assignments + [.typed(query)])
        query = ""
    }
}
