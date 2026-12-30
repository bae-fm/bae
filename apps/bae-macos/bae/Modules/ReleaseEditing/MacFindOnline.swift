import BaeKit
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// Find online, in two sections with one open at a time: Automatic, the
/// identify run and its matches, and Search, the typed-search form and its
/// results. Collapsing Automatic does not cancel its run.
struct MacFindOnline: View {
    @CountsBody(MacFindOnline.self)
    private var countsBody

    let state: ImportSearchState
    /// Leave the pane. `nil` for a surface that owns its own way out.
    let onBack: (() -> Void)?
    /// Take the candidate off the identification queue and leave the pane as
    /// `onBack` does; `nil` for a surface whose candidate is never queued.
    let onCancelIdentification: (() -> Void)?
    /// The typed-search form as the candidate stores it.
    let form: CandidateSearchState
    /// The form as the person left it, to store with the candidate.
    let onCommitForm: (CandidateSearchState) -> Void
    /// Search with the form as it stands.
    let onSearch: (CandidateSearchState) -> Void
    /// Re-ask only the providers whose part of the search failed.
    let onRetrySearch: () -> Void
    /// Open settings on the Discogs page.
    let onOpenSettings: () -> Void
    /// Leave an identifier (Disc ID, barcode, catalog number) out of the run,
    /// or ask about it again.
    let onToggleLookup: (BridgeLookupChoiceEdit) -> Void
    /// Re-ask only the lookups that failed, keeping what the others found.
    let onRetryFailed: () -> Void
    /// Fetch again the cover of the pick, whose fetch failed; `nil` for a
    /// surface with no pick to fetch a cover for.
    let onRetryCover: (() -> Void)?
    /// Search by the words the person left in the title chip.
    let onEditTitleSearch: (_ album: String, _ artist: String) -> Void
    /// A pressing row was picked.
    let onSelect: (Pressing) -> Void
    /// Keep the folder's own draft over what the lookup offered; `nil` for a
    /// surface with no draft of its own to keep.
    let onKeepOwnDraft: (() -> Void)?
    /// Link the folder to the album the offered pressings are of, its
    /// pressing unknown; `nil` for a surface with no folder to link.
    let onLinkSharedAlbum: (() -> Void)?
    /// Which section is open, as the candidate's session says.
    let openSection: FindOnlineSection
    /// Open one section.
    let onOpenSection: (FindOnlineSection) -> Void

    /// Whether the Discogs bar shows above both sections: while Discogs
    /// can't be asked, until the person puts it away for the session.
    let showsDiscogsBar: Bool
    /// Put the Discogs bar away for the session.
    let onDismissDiscogsBar: () -> Void

    init(
        state: ImportSearchState,
        onBack: (() -> Void)?,
        onCancelIdentification: (() -> Void)?,
        form: CandidateSearchState,
        onCommitForm: @escaping (CandidateSearchState) -> Void,
        onSearch: @escaping (CandidateSearchState) -> Void,
        onRetrySearch: @escaping () -> Void,
        onOpenSettings: @escaping () -> Void,
        onToggleLookup: @escaping (BridgeLookupChoiceEdit) -> Void,
        onRetryFailed: @escaping () -> Void,
        onRetryCover: (() -> Void)?,
        onEditTitleSearch:
            @escaping (_ album: String, _ artist: String) -> Void,
        onSelect: @escaping (Pressing) -> Void,
        onKeepOwnDraft: (() -> Void)?,
        onLinkSharedAlbum: (() -> Void)?,
        openSection: FindOnlineSection,
        onOpenSection: @escaping (FindOnlineSection) -> Void,
        showsDiscogsBar: Bool,
        onDismissDiscogsBar: @escaping () -> Void,
        showsNarrowedOut: Bool = false
    ) {
        _narrowedOutExpanded = State(initialValue: showsNarrowedOut)
        self.state = state
        self.onBack = onBack
        self.onCancelIdentification = onCancelIdentification
        self.form = form
        self.onCommitForm = onCommitForm
        self.onSearch = onSearch
        self.onRetrySearch = onRetrySearch
        self.onOpenSettings = onOpenSettings
        self.onToggleLookup = onToggleLookup
        self.onRetryFailed = onRetryFailed
        self.onRetryCover = onRetryCover
        self.onEditTitleSearch = onEditTitleSearch
        self.onSelect = onSelect
        self.onKeepOwnDraft = onKeepOwnDraft
        self.onLinkSharedAlbum = onLinkSharedAlbum
        self.openSection = openSection
        self.onOpenSection = onOpenSection
        self.showsDiscogsBar = showsDiscogsBar
        self.onDismissDiscogsBar = onDismissDiscogsBar
    }

    /// Each new value gives the form's first field the keyboard.
    @State
    private var formFocusRequest = 0
    // periphery:ignore - the Automatic section reads it through
    // `$narrowedOutExpanded`, which periphery does not count as a read.
    /// Whether the releases agreement narrowed out are shown; closed at first.
    @State
    private var narrowedOutExpanded = false
    // periphery:ignore - the Automatic section reads it through
    // `$catalogCandidatesListed`, which periphery does not count as a read.
    /// Whether the catalog numbers nothing confirmed are listed; folded at
    /// first.
    @State
    private var catalogCandidatesListed = false

    var body: some View {
        VStack(spacing: 0) {
            FindOnlineHeader(onBack: onBack)
                .disabled(!state.isActionable)
            MacDivider()
            notices
            sections
        }
        .countsLayout(countsBody)
    }

    /// Automatic and Search, each with its header.
    private var sections: some View {
        Group {
            FindOnlineSectionHeader(
                section: .automatic,
                isOpen: openSection == .automatic,
                glyph: FindOnlineSectionGlyph(
                    identifyState: state.identifyState,
                    hasGroups: state.hasIdentifiedGroups
                ),
                onOpen: { onOpenSection(.automatic) }
            )
            .equatable()
            .disabled(!state.isActionable)
            if openSection == .automatic {
                FindOnlineAutomaticSection(
                    state: state,
                    onOpenSettings: onOpenSettings,
                    onToggleLookup: onToggleLookup,
                    onRetryFailed: onRetryFailed,
                    onRetryCover: onRetryCover,
                    onEditTitleSearch: onEditTitleSearch,
                    onSelect: onSelect,
                    onSearchManually: searchManually,
                    onCancelIdentification: onCancelIdentification,
                    onKeepOwnDraft: onKeepOwnDraft,
                    onLinkSharedAlbum: onLinkSharedAlbum,
                    narrowedOutExpanded: $narrowedOutExpanded,
                    catalogCandidatesListed: $catalogCandidatesListed,
                )
                .frame(
                    maxWidth: .infinity,
                    maxHeight: .infinity,
                    alignment: .top
                )
            }
            MacDivider()
            FindOnlineSectionHeader(
                section: .search,
                isOpen: openSection == .search,
                // The typed search's state shows in the Search section, as
                // the board draws it, and not in its header.
                glyph: .none,
                onOpen: { onOpenSection(.search) }
            )
            .equatable()
            .disabled(!state.isActionable)
            if openSection == .search {
                searchContent
                    .frame(
                        maxWidth: .infinity,
                        maxHeight: .infinity,
                        alignment: .top
                    )
            }
        }
    }

    /// Above both sections: the Discogs bar, since neither asked Discogs,
    /// and the pane's failed command.
    @ViewBuilder
    private var notices: some View {
        if showsDiscogsBar || state.error != nil || state.musicBrainzBusy {
            VStack(spacing: ThemeSpace.group) {
                // Once dismissed the bar stays hidden for the session.
                if showsDiscogsBar {
                    FindOnlineDiscogsBar(
                        onOpenSettings: onOpenSettings,
                        onDismiss: onDismissDiscogsBar
                    )
                    .equatable()
                    .disabled(!state.isActionable)
                }
                if let error = state.error {
                    MacNotice(error: error)
                }
                // Once, above both sections, while the candidate's
                // identification, typed search or *Not sure* waits on
                // MusicBrainz.
                if state.musicBrainzBusy {
                    MusicBrainzBusyLine()
                }
            }
            // The pane's other rows never take the room the notices' words
            // need.
            .fixedSize(horizontal: false, vertical: true)
            .padding(ThemeSpace.group)
        }
    }

    /// Whether the bar shows: while Discogs can't be asked for want of a key,
    /// until the person puts it away for the session.
    static func showsDiscogsBar(_ config: Config, dismissed: Bool) -> Bool {
        config.discogsKeyNeeded && !dismissed
    }

    /// Open Search with the cursor in its first field, seeding Artist from the
    /// folder's text when Artist and Album are both empty.
    private func searchManually() {
        onOpenSection(.search)
        formFocusRequest += 1
        guard form.searchArtist.isEmpty, form.searchAlbum.isEmpty else {
            return
        }
        if let seed = state.signals?.text.freeText.first {
            var seeded = form
            seeded.searchArtist = seed
            onCommitForm(seeded)
        }
    }

    // MARK: - SEARCH

    /// The form, with what it turned up beneath it.
    private var searchContent: some View {
        VStack(spacing: 0) {
            ImportSearchFormView(
                form: form,
                onCommit: onCommitForm,
                signals: state.signals,
                artworkImage: state.artworkImage,
                focusRequest: formFocusRequest,
                onSearch: onSearch,
            )
            .disabled(!state.isActionable)
            if let failure = state.search.error {
                MacNotice(error: failure)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.horizontal, ThemeSpace.group)
                    .padding(.top, ThemeSpace.group)
            }
            else if let search = state.search.value {
                FindOnlineSearchResults(
                    search: search,
                    isImporting: state.isImporting,
                    loadingPick: state.loadingPick,
                    releaseSelectionFailure: state.releaseSelectionFailure,
                    onRetry: onRetrySearch,
                    onSelect: onSelect,
                )
                .disabled(!state.isActionable)
            }
        }
        // The results end the section on their own space; a form alone, or
        // with the failure under it, ends it on a group space, as the board's
        // section body does.
        .padding(
            .bottom,
            state.search.error == nil && state.search.value != nil
                ? 0 : ThemeSpace.group
        )
    }
}
