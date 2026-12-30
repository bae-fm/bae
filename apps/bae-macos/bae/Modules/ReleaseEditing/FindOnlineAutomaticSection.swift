import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SearchSignals
import SwiftUI

/// The AUTOMATIC section's content: the run's band of identifiers with what it
/// matched beneath, scrolling together — or, with nothing to lay out, one line
/// saying so and the one thing to do.
///
/// Which of those it is, is `FindOnlineResultArea`'s answer, read off the
/// identify state. Everything the section shows hangs off that one reading,
/// so the whole of it lives here rather than in the pane that stacks the two
/// section headers.
struct FindOnlineAutomaticSection: View {
    @CountsBody(FindOnlineAutomaticSection.self)
    private var countsBody

    let state: ImportSearchState
    /// Open settings on the Discogs page — offered when no source is on.
    let onOpenSettings: () -> Void
    /// Turn one identifier in the band over — the Disc ID, a barcode, a
    /// catalog number. Core re-derives the state the import projection
    /// delivers from what the candidate's choices then say.
    let onToggleLookup: (BridgeLookupChoiceEdit) -> Void
    /// Re-ask only the lookups that failed, keeping what the others found.
    let onRetryFailed: () -> Void
    /// Fetch again the cover of the pick, whose fetch failed; `nil` where
    /// the surface has no pick to fetch a cover for.
    let onRetryCover: (() -> Void)?
    /// Search by the words the person left in the title chip.
    let onEditTitleSearch: (_ album: String, _ artist: String) -> Void
    /// A pressing row was picked — the flow opens the docked confirm pane.
    let onSelect: (Pressing) -> Void
    /// Hand the pane over to SEARCH with the cursor in its first field.
    let onSearchManually: () -> Void
    /// Take the candidate off the identification queue and go back to the
    /// draft; `nil` where the surface's candidate is never queued.
    let onCancelIdentification: (() -> Void)?
    /// Keep the folder's own draft over what the lookup offered; `nil` where
    /// the surface has no draft of its own to keep.
    let onKeepOwnDraft: (() -> Void)?
    /// Link the folder to the album the offered pressings are of, its
    /// pressing unknown; `nil` where the surface has no folder to link.
    let onLinkSharedAlbum: (() -> Void)?
    /// Whether the releases agreement narrowed out are showing. Held by the
    /// pane, which outlives this section: collapsing AUTOMATIC and opening it
    /// again leaves the disclosure as the person left it.
    @Binding
    var narrowedOutExpanded: Bool
    /// Whether the catalog numbers nothing confirmed are listed in the band,
    /// held by the pane for the same reason.
    @Binding
    var catalogCandidatesListed: Bool

    /// Whether any source is asked is core's answer, carried on the config the
    /// app observes: adding a token in Settings takes the notice away while
    /// the pane is open. With none, there is nothing to start: core refuses to
    /// switch off the last source, so this is reachable only by a source
    /// losing its credential after being left as the only one switched on.
    @Environment(ConfigStore.self)
    private var configStore

    private var area: FindOnlineResultArea {
        if let failure = state.identification.error {
            return .readFailed(failure)
        }
        return FindOnlineResultArea(
            identifyState: state.identifyState,
            hasGroups: state.hasIdentifiedGroups
        )
    }

    var body: some View {
        Group {
            switch area {
            case .unread:
                EmptyView()
            case .readFailed(let failure):
                readFailure(failure)
                    // The section's own space round its content, as the
                    // board's section body sets it.
                    .padding(.horizontal, ThemeSpace.group)
                    .padding(.top, ThemeSpace.inline)
                    .padding(.bottom, ThemeSpace.group)
            case .notStarted:
                FindOnlineEmptyZone {
                    if configStore.config.hasSourceToSearch {
                        // Nothing has run for this candidate. Starting one is the
                        // card's own action, so what is left here is the other way
                        // to a release: asking for it by name.
                        SearchManuallyButton(action: onSearchManually)
                    }
                    else {
                        Text("No source to search")
                            .foregroundStyle(Theme.textSecondary)
                        MacButton(
                            "Open settings",
                            kind: .primary,
                            action: onOpenSettings
                        )
                        .small()
                    }
                }
                .disabled(!state.isActionable)
            case .queued:
                FindOnlineEmptyZone {
                    Text("Queued to be identified")
                        .foregroundStyle(Theme.textSecondary)
                    if let onCancelIdentification {
                        MacButton("Cancel", action: onCancelIdentification)
                            .small()
                    }
                }
                .disabled(!state.isActionable)
            case .noSignals:
                FindOnlineEmptyZone {
                    if let needsYou = state.needsYou {
                        Text(verbatim: needsYou.sentence)
                            .multilineTextAlignment(.center)
                    }
                    else {
                        Text("No Disc ID, barcode, or catalog number found")
                            .foregroundStyle(Theme.textSecondary)
                    }
                    SearchManuallyButton(action: onSearchManually)
                    keepOwnDraft
                }
                .disabled(!state.isActionable)
            case .error(let failure):
                FindOnlineErrorNotice(failure: failure, onRetry: onRetryFailed)
                    .disabled(!state.isActionable)
            case .identifying, .groups, .nothingFound, .awaitingCatalog,
                .failureLines:
                ScrollView {
                    VStack(alignment: .leading, spacing: 0) {
                        if let sentence = headerSentence {
                            NeedsYouSentence(text: sentence)
                                .disabled(!state.isActionable)
                            MacDivider()
                                .padding(.horizontal, ThemeSpace.group)
                        }
                        if let run = state.run {
                            MacIdentifierBand(
                                run: run,
                                onToggleLookup: onToggleLookup,
                                onRetryFailed: onRetryFailed,
                                onEditTitleSearch: onEditTitleSearch,
                                listsCatalogCandidates: $catalogCandidatesListed
                            )
                            // The section's own space round the band, as the
                            // board's section body sets it: the first child of
                            // the body sits an inline space down, and a child
                            // after the sentence's rule a group space.
                            .padding(
                                .top,
                                headerSentence == nil
                                    ? ThemeSpace.inline : ThemeSpace.group
                            )
                            .padding(.bottom, ThemeSpace.group)
                            .padding(.horizontal, ThemeSpace.group)
                            .disabled(!state.isActionable)
                            MacDivider()
                                .padding(.horizontal, ThemeSpace.group)
                        }
                        belowBand
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var belowBand: some View {
        switch area {
        case .identifying:
            if state.hasIdentifiedGroups {
                identifiedList { narrowedOut }
            }
            else {
                sectionEnd
            }
        case .groups:
            identifiedList {
                // The run picked a release and could not apply it: why, with
                // the retry, since the band has no failed cell to offer one.
                if let failures = state.failureLines?.pickFailures {
                    FindOnlineFailureLines(
                        failures: failures,
                        followsBand: true,
                        onRetry: onRetryFailed
                    )
                }
                coverFailure
                // A folder waiting on the person heads the page with why.
                if state.needsYou == nil,
                    let folderCheck = state.folderCheck?.localizedText
                {
                    MacPressingNote(text: folderCheck, warning: true)
                }
                // Right under the offered rows, above the ones agreement set
                // aside: the answer for a person who cannot tell them apart.
                linkSharedAlbum
                narrowedOut
                ForEach(
                    state.failureLines?.missingSearches ?? [],
                    id: \.self
                ) {
                    MacPressingNote(text: Self.missingText($0))
                }
                keepOwnDraft
            }
        case .nothingFound:
            FindOnlineEmptyZone {
                Text("No results")
                    .foregroundStyle(Theme.textSecondary)
                SearchManuallyButton(action: onSearchManually)
                keepOwnDraft
            }
            .disabled(!state.isActionable)
        case .failureLines:
            if let lines = state.failureLines {
                // No cell shows these, so none offers their retry: the lines
                // do.
                FindOnlineFailureLines(
                    failures: lines.all,
                    followsBand: state.run != nil,
                    onRetry: onRetryFailed
                )
                .disabled(!state.isActionable)
            }
            else {
                sectionEnd
            }
        case .awaitingCatalog:
            FindOnlineEmptyZone { keepOwnDraft }
                .disabled(!state.isActionable)
        case .notStarted, .queued, .noSignals, .error, .unread, .readFailed:
            EmptyView()
        }
    }

    /// The pick's cover could not be fetched: why, with the retry of that
    /// fetch alone, which is off while the release imports. A catalog that did
    /// not answer reads as a failed lookup does, and any other failure as the
    /// cover gallery's does.
    @ViewBuilder
    private var coverFailure: some View {
        if let onRetryCover, let failure = state.coverFailure {
            switch failure {
            case .lookup(let failure):
                FindOnlineFailureLines(
                    failures: [failure],
                    followsBand: true,
                    onRetry: onRetryCover
                )
                .disabled(state.isImporting)
                // The list pads what closes it by a group, which the lines
                // take in, as the board's section body does.
                .padding(-ThemeSpace.group)
            case .other(let error):
                if let shown = CoverGalleryState.lookupFailure(error) {
                    MacNotice(
                        error: shown,
                        action: ErrorAction(
                            isDisabled: state.isImporting,
                            perform: onRetryCover
                        )
                    )
                    .fixedSize(horizontal: false, vertical: true)
                }
            }
        }
    }

    /// The section's own space under the band's rule, which a section with
    /// nothing below the band still has, as the board's section body does.
    private var sectionEnd: some View {
        Color.clear.frame(height: ThemeSpace.group)
    }

    /// The sentence heading a page whose folder waits on the person, where
    /// the page lists what was found or found nothing.
    private var headerSentence: String? {
        switch area {
        case .groups, .awaitingCatalog, .nothingFound:
            state.needsYou?.sentence
        case .identifying, .failureLines, .notStarted,
            .queued, .noSignals, .error, .unread, .readFailed:
            nil
        }
    }

    /// Whether the rows the signals agreed away show on their cards, under
    /// every card and above what the list says about itself. Nothing narrowed,
    /// nothing to disclose.
    @ViewBuilder
    private var narrowedOut: some View {
        if state.narrowedOutCount > 0 {
            MacNarrowedOut(
                count: state.narrowedOutCount,
                isExpanded: $narrowedOutExpanded
            )
        }
    }

    /// The matches with the rows that follow them, or in their place why the
    /// matches could not be read.
    @ViewBuilder
    private func identifiedList<Trailing: View>(
        @ViewBuilder trailing: @escaping () -> Trailing
    ) -> some View {
        if let failure = state.matches.error {
            readFailure(failure)
                .padding(ThemeSpace.group)
        }
        else {
            ReleaseGroupListContent(
                groups: state.identifiedGroups,
                showsNarrowedOut: narrowedOutExpanded,
                isImporting: state.isImporting,
                kinds: (state.run?.foundKinds ?? []).map(PressingKind.init),
                loadingPick: state.loadingPick,
                releaseSelectionFailure: state.releaseSelectionFailure,
                onRetryUnread: onRetryFailed,
                onSelect: onSelect,
                trailing: trailing,
            )
            .disabled(!state.isActionable)
        }
    }

    /// Why a read of this section failed, where what it reads would show.
    /// Its Details opens on a folder that takes no work too.
    private func readFailure(_ failure: DisplayError) -> some View {
        MacNotice(error: failure)
            .fixedSize(horizontal: false, vertical: true)
    }

    /// The line closing the list for a failed lookup whose results the list
    /// is missing. The line names the step as well as the source, because
    /// the source's other steps may have answered, and those results are on
    /// the list.
    static func missingText(_ search: BridgeMissingSearch) -> String {
        let source = bridgeCatalogName(catalog: search.source)
        let step = SignalBadgeStyle.sentenceLabel(for: search.step)
        return String(
            localized: "\(source) \(step) results are missing from this list."
        )
    }
}

// MARK: - Answering a folder that waits on the person

extension FindOnlineAutomaticSection {
    /// The way to answer a folder waiting on the person with its own draft,
    /// worded for whether the page offered releases to pick from.
    @ViewBuilder
    private var keepOwnDraft: some View {
        if let needsYou = state.needsYou, let onKeepOwnDraft {
            MacAnswerAction(
                title: Self.keepOwnDraftTitle(needsYou),
                subtitle: Self.keepOwnDraftSubtitle(needsYou),
                off: state.isImporting,
                action: onKeepOwnDraft
            )
        }
    }

    /// The words of the way to keep the folder's own draft: none of these
    /// where the page offered releases, keep mine where it offered none.
    static func keepOwnDraftTitle(_ needsYou: BridgeNeedsYouReason) -> String {
        needsYou.offeredReleases
            ? String(localized: "None of these")
            : String(localized: "Keep my info")
    }

    /// The line under the button: where the page offered releases, it says
    /// what the button does, since "None of these" doesn't; where it offered
    /// none, the button's own title says that, so the line gives only why.
    static func keepOwnDraftSubtitle(_ needsYou: BridgeNeedsYouReason) -> String
    {
        needsYou.offeredReleases
            ? String(localized: "Keep my info; it is not in the catalogs")
            : String(localized: "It is not in the catalogs")
    }

    /// The way to answer a folder whose copy is one of several pressings of
    /// one album, without saying which: offered where core says the rows
    /// are that.
    @ViewBuilder
    private var linkSharedAlbum: some View {
        if state.offersSharedAlbum, let onLinkSharedAlbum {
            MacAnswerAction(
                title: String(localized: "Not sure"),
                subtitle: String(
                    localized:
                        "Use what these releases share; leave the rest as is"
                ),
                off: state.isImporting,
                action: onLinkSharedAlbum
            )
        }
    }
}

/// What happened to a folder that waits on the person, in one plain sentence
/// over everything the page lists.
private struct NeedsYouSentence: View {
    @CountsBody(NeedsYouSentence.self)
    private var countsBody

    let text: String

    var body: some View {
        Text(verbatim: text)
            .themeText(.body)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, ThemeSpace.group)
            // The section body's own space, as the board sets it: the first
            // child sits an inline space down, and a group space follows it.
            .padding(.top, ThemeSpace.inline)
            .padding(.bottom, ThemeSpace.group)
            .countsLayout(countsBody)
    }
}
