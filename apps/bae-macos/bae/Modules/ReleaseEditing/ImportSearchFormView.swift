import BaeKit
import BaeKitViews
import FormFields
import MacComponents
import MacServices
import SwiftUI

/// The typed-search form: the query kind, its fields with suggestions from the
/// folder's scanned text, and Search.
///
/// What is typed is stored with the candidate, committed when a field is left,
/// the query kind changes, or Search is pressed.
struct ImportSearchFormView: View {
    @CountsBody(ImportSearchFormView.self)
    private var countsBody

    /// The form as the candidate stores it; the fields follow it while nothing
    /// is being typed.
    let form: CandidateSearchState
    /// The form as the person left it, to store with the candidate.
    let onCommit: (CandidateSearchState) -> Void
    let signals: Signals?
    /// The image of the artwork bae is reading, once it reads one.
    let artworkImage: BridgeArtworkImageNumber?
    /// A request for the first field shown to take the keyboard; each request
    /// is a new value.
    let focusRequest: Int
    /// Search with the form as it stands.
    let onSearch: (CandidateSearchState) -> Void

    /// What the fields hold now, replaced by a new `form` only while nothing
    /// is being typed.
    @State
    private var draft: CandidateSearchState
    @FocusState
    private var barcodeHasFocus: Bool
    @State
    private var isEditing = false

    private var activeTab: SearchTab { draft.activeTab }

    init(
        form: CandidateSearchState,
        onCommit: @escaping (CandidateSearchState) -> Void,
        signals: Signals?,
        artworkImage: BridgeArtworkImageNumber?,
        focusRequest: Int,
        onSearch: @escaping (CandidateSearchState) -> Void
    ) {
        self.form = form
        self.onCommit = onCommit
        self.signals = signals
        self.artworkImage = artworkImage
        self.focusRequest = focusRequest
        self.onSearch = onSearch
        // The fields' first draw shows the stored form.
        _draft = State(initialValue: form)
    }

    private var isSearchDisabled: Bool {
        switch draft.activeTab {
        case .general:
            draft.searchArtist.isEmpty && draft.searchAlbum.isEmpty
        case .catalogNumber:
            draft.searchCatalog.isEmpty
        case .barcode:
            draft.searchBarcode.isEmpty
        }
    }

    private func submitSearch() {
        guard !isSearchDisabled else { return }
        commit()
        onSearch(draft)
    }

    /// Store the form as it stands; the store keeps a form equal to the one it
    /// holds as it is. Reads only the form's state, so a field that keeps
    /// this as its callback from an earlier draw stores what is typed now.
    private func commit() {
        onCommit(draft)
    }

    private func text(_ field: WritableKeyPath<CandidateSearchState, String>)
        -> Binding<String>
    {
        Binding(
            get: { draft[keyPath: field] },
            set: { draft[keyPath: field] = $0 }
        )
    }

    /// Take what the person typed into `field`: typing marks the form as being
    /// edited, so a value landing from core waits until the field is left.
    private func typed(
        _ field: WritableKeyPath<CandidateSearchState, String>,
        _ text: String
    ) {
        isEditing = true
        draft[keyPath: field] = text
    }

    private func editingEnded() {
        isEditing = false
        commit()
    }

    /// Suggestions shared by Artist and Album, since text recognition often
    /// runs adjacent cover lines together.
    private var generalSuggestions: [String] {
        signals?.text.freeText ?? []
    }

    private var catalogSuggestions: [String] {
        signals?.text.catalogValues ?? []
    }

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            MacSegmentedControl(
                selectedIndex: Binding(
                    get: { draft.activeTab.segment },
                    set: { index in
                        draft.activeTab = SearchTab.allCases[index]
                        commit()
                    }
                ),
                segments: SearchTab.allCases.map {
                    MacSegmentedControl.Segment(
                        label: $0.title,
                        systemImage: nil
                    )
                },
                fillsWidth: true
            )

            fields

            MacButton("Search", action: submitSearch)
                .controlSize(.small)
                .disabled(isSearchDisabled)
            if let note = Self.artworkReadNote(
                signals?.text,
                image: artworkImage,
                tab: activeTab
            ) {
                Text(verbatim: note)
                    .themeText(.body)
                    .foregroundStyle(Theme.textTertiary)
            }
        }
        .padding(.horizontal, ThemeSpace.group)
        .padding(.top, ThemeSpace.inline)
        .animation(nil, value: activeTab)
        .onChange(of: form) { _, stored in
            if !isEditing {
                draft = stored
            }
        }
        .onChange(of: barcodeHasFocus) { _, focused in
            isEditing = focused
            if !focused {
                commit()
            }
        }
        // Clicking another candidate does not end the field edit first, so
        // what was typed goes with the candidate as the pane leaves it.
        .onDisappear(perform: commit)
        .countsLayout(countsBody)
    }

    /// The line under the fields while core still reads the artwork, which
    /// can add suggestions, naming `image` once there is one: `nil` once it
    /// is read, and on the barcode tab, whose field takes none.
    static func artworkReadNote(
        _ text: BridgeTextSignal?,
        image: BridgeArtworkImageNumber?,
        tab: SearchTab
    ) -> String? {
        guard text?.isScanning == true, tab != .barcode else { return nil }
        if let image {
            return String(
                localized:
                    "Reading the artwork for suggestions, \(Int(image.position)) of \(Int(image.total))…",
                comment:
                    "Find online search form, under the artist, album or catalog number field: bae reads text from the folder's artwork; %1$lld is the image being read, %2$lld how many there are."
            )
        }
        return String(
            localized: "Reading the artwork for suggestions…",
            comment:
                "Find online search form, under the artist, album or catalog number field: bae still reads text from the folder's artwork, which can add suggestions."
        )
    }

    @ViewBuilder
    private var fields: some View {
        switch activeTab {
        case .general:
            FieldColumn {
                MacTextField("Artist", labelHidden: true) {
                    AutocompleteTextField(
                        text: draft.searchArtist,
                        onTextChange: { typed(\.searchArtist, $0) },
                        placeholder: String(localized: "Artist"),
                        suggestions: generalSuggestions,
                        focusRequest: focusRequest,
                        onSubmit: submitSearch,
                        onEditingEnded: editingEnded,
                    )
                    .equatable()
                }
                MacTextField("Album", labelHidden: true) {
                    AutocompleteTextField(
                        text: draft.searchAlbum,
                        onTextChange: { typed(\.searchAlbum, $0) },
                        placeholder: String(localized: "Album"),
                        suggestions: generalSuggestions,
                        onSubmit: submitSearch,
                        onEditingEnded: editingEnded,
                    )
                    .equatable()
                }
            }
        case .catalogNumber:
            FieldColumn {
                MacTextField("Catalog #", labelHidden: true) {
                    AutocompleteTextField(
                        text: draft.searchCatalog,
                        onTextChange: { typed(\.searchCatalog, $0) },
                        placeholder: String(localized: "e.g. WPCR-80001"),
                        suggestions: catalogSuggestions,
                        focusRequest: focusRequest,
                        onSubmit: submitSearch,
                        onEditingEnded: editingEnded,
                    )
                    .equatable()
                }
            }
        case .barcode:
            FieldColumn {
                MacTextField("Barcode", labelHidden: true) {
                    BoxedField(
                        placeholder: "e.g. 4943674251780",
                        text: text(\.searchBarcode),
                        focus: $barcodeHasFocus
                    )
                    .onFieldSubmit(submitSearch)
                    // Like the autocomplete fields: serve a pending request
                    // when the field shows, and each new one as it arrives.
                    .onChange(of: focusRequest, initial: true) { _, request in
                        if request != 0 {
                            barcodeHasFocus = true
                        }
                    }
                }
            }
        }
    }
}
