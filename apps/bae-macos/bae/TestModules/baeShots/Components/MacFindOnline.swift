import BaeKit
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    public static var macFindOnlineScenes: [ShotScene] {
        [
            component(
                "mac.component.find-online.default",
                width: 842,
                height: 340,
                images: PreviewData.artImageStore()
            ) {
                findOnline(height: 340)
            },
            component(
                "mac.component.find-online.command-failed",
                width: 842,
                height: 392,
                images: PreviewData.artImageStore()
            ) {
                findOnline(
                    height: 392,
                    state: PreviewData.searchState(
                        identifyState: .notFoundAnywhere(
                            run: PreviewData.identifyRunNothingFound
                        ),
                        signals: PreviewData.settledSignals,
                        error: BridgePaneFailure(
                            command: .changeLookups,
                            error: .Diagnostic(
                                category: .database,
                                detail: "the lookups could not be saved"
                            )
                        )
                        .displayError
                    )
                )
            },
            component(
                "mac.component.find-online.no-discogs-bar",
                width: 842,
                height: 240,
                images: PreviewData.artImageStore()
            ) {
                findOnline(height: 240, showsDiscogsBar: false)
            },
            component(
                "mac.component.find-online.not-started",
                width: 842,
                height: 280,
                images: PreviewData.artImageStore()
            ) {
                findOnline(
                    height: 280,
                    state: PreviewData.searchStateIdle,
                    atContentHeight: true
                )
            },
            component(
                "mac.component.find-online.working",
                width: 842,
                height: 256,
                images: PreviewData.artImageStore()
            ) {
                findOnline(
                    height: 256,
                    state: PreviewData.searchState(
                        identifyState: .triangulating(
                            run: PreviewData.identifyRunNothingFound,
                            narrowedOutCount: 0
                        ),
                        signals: PreviewData.settledSignals
                    ),
                    atContentHeight: true
                )
            },
            component(
                "mac.component.find-online.musicbrainz-busy",
                width: 842,
                height: 296,
                images: PreviewData.artImageStore()
            ) {
                findOnline(
                    height: 296,
                    state: PreviewData.searchState(
                        identifyState: .triangulating(
                            run: PreviewData.identifyRunNothingFound,
                            narrowedOutCount: 0
                        ),
                        signals: PreviewData.settledSignals,
                        musicBrainzBusy: true
                    ),
                    atContentHeight: true
                )
            },
            component(
                "mac.component.find-online.failed",
                width: 842,
                height: 256,
                images: PreviewData.artImageStore()
            ) {
                findOnline(
                    height: 256,
                    state: PreviewData.searchState(
                        identifyState: .failed(
                            run: PreviewData.identifyRunNothingFound,
                            failureLines: nil,
                            narrowedOutCount: 0,
                            offersSharedAlbum: false
                        ),
                        signals: PreviewData.settledSignals
                    ),
                    atContentHeight: true
                )
            },
            component(
                "mac.component.find-online.sentence",
                width: 842,
                height: 381,
                images: PreviewData.artImageStore()
            ) {
                findOnline(
                    height: 381,
                    state: PreviewData.searchStateNotFoundNeedsYou,
                    keepsOwnDraft: false
                )
            },
            component(
                "mac.component.find-online.nothing-found-an-answer",
                width: 842,
                height: 431,
                images: PreviewData.artImageStore()
            ) {
                findOnline(
                    height: 431,
                    state: PreviewData.searchStateNotFoundNeedsYou
                )
            },
            findOnlineScene(
                "mac.component.find-online.found",
                height: 395,
                state: try PreviewData.searchStateFoundBoard(),
                showsDiscogsBar: true
            ),
            findOnlineScene(
                "mac.component.find-online.queued",
                height: 300,
                state: PreviewData.searchState(identifyState: .queued),
                showsDiscogsBar: true
            ),
            findOnlineScene(
                "mac.component.find-online.no-signals",
                height: 204,
                state: PreviewData.searchStateNoSignals
            ),
            findOnlineScene(
                "mac.component.find-online.awaiting-a-catalog-number",
                height: 192,
                state: PreviewData.searchStateAwaitingCatalog
            ),
            findOnlineScene(
                "mac.component.find-online.failure-lines",
                height: 260,
                state: PreviewData.searchState(
                    identifyState: .failed(
                        run: PreviewData.identifyRunFailureBoard,
                        failureLines: failureLines,
                        narrowedOutCount: 0,
                        offersSharedAlbum: false
                    ),
                    signals: PreviewData.settledSignals
                )
            ),
            findOnlineScene(
                "mac.component.find-online.failure-lines-no-band",
                height: 194,
                state: PreviewData.searchState(
                    identifyState: .failed(
                        run: nil,
                        failureLines: BridgeFailureLines(
                            all: [
                                BridgeCatalogFailure(
                                    source: .discogs,
                                    failure: .timeout
                                )
                            ],
                            pickFailures: nil,
                            missingSearches: []
                        ),
                        narrowedOutCount: 0,
                        offersSharedAlbum: false
                    )
                )
            ),
            // The board draws the whole pane, Search's heading at its foot.
            findOnlineScene(
                "mac.component.find-online.error",
                height: 408,
                state: PreviewData.searchState(
                    identifyState: .error(
                        failure: BridgeInternalFailure(
                            detail: "checking the library: the store is locked"
                        )
                    )
                )
            ),
            findOnlineScene(
                "mac.component.find-online.unread",
                height: 108,
                state: PreviewData.searchState(identifyState: nil)
            ),
            findOnlineScene(
                "mac.component.find-online.collapsed-nothing-found",
                height: 260,
                state: PreviewData.searchStateNotFound,
                openSection: .search
            ),
            findOnlineScene(
                "mac.component.find-online.collapsed-no-signals",
                height: 260,
                state: PreviewData.searchStateNoSignals,
                openSection: .search
            ),
            findOnlineScene(
                "mac.component.find-online.set-aside-closed",
                height: 293,
                state: try PreviewData.searchStatePressingBoard(
                    excluded: [.europe, .japan, .vinylReissue]
                )
            ),
            findOnlineScene(
                "mac.component.find-online.set-aside-shown",
                height: 323,
                state: try PreviewData.searchStatePressingBoard(
                    excluded: [.europe]
                ),
                showsNarrowedOut: true
            ),
            findOnlineScene(
                "mac.component.find-online.cover-failed",
                height: 347,
                state: try PreviewData.searchStatePressingBoard(
                    coverFailure: .lookup(
                        failure: BridgeCatalogFailure(
                            source: .musicBrainz,
                            failure: .timeout
                        )
                    )
                )
            ),
            findOnlineScene(
                "mac.component.find-online.cover-not-kept",
                height: 317,
                state: try PreviewData.searchStatePressingBoard(
                    coverFailure: .other(
                        error: .Diagnostic(
                            category: .database,
                            detail: "the library is locked"
                        )
                    )
                )
            ),
            findOnlineScene(
                "mac.component.find-online.sole-match-no-tracks",
                height: 291,
                state: try PreviewData.searchStatePressingBoard(
                    folderCheck: .sourceTracksUnknown
                )
            ),
            findOnlineScene(
                "mac.component.find-online.sole-match-being-read",
                height: 287,
                state: try PreviewData.searchStatePressingBoard(
                    usIsBeingRead: true
                )
            ),
            findOnlineScene(
                "mac.component.find-online.search-reading-artwork",
                height: 284,
                state: PreviewData.searchState(
                    identifyState: .notFoundAnywhere(
                        run: PreviewData.identifyRunNothingFound
                    ),
                    signals: Signals(
                        bridge: BridgeSignals(
                            text: .scanning(
                                catalogs: [],
                                freeText: ["Album Title"]
                            )
                        )
                    ),
                    artworkImage: BridgeArtworkImageNumber(
                        position: 3,
                        total: 9
                    )
                ),
                openSection: .search
            ),
            findOnlineScene(
                "mac.component.find-online.matches-failed",
                height: 208,
                state: PreviewData.searchState(
                    identifyState: .found(
                        run: PreviewData.identifyRunNothingFound,
                        trackCount: 10,
                        narrowedOutCount: 0,
                        folderCheck: nil,
                        offersSharedAlbum: false,
                        coverFailure: nil
                    ),
                    // Core says the run has matches, whose own read failed.
                    groups: [PreviewData.searchGroupExact],
                    signals: PreviewData.settledSignals,
                    matchesFailure: libraryFailure
                )
            ),
            findOnlineScene(
                "mac.component.find-online.run-state-failed",
                height: 164,
                state: PreviewData.searchState(
                    identifyState: nil,
                    runFailure: libraryFailure
                )
            ),
            findOnlineScene(
                "mac.component.find-online.search-failed",
                height: 312,
                state: PreviewData.searchState(
                    identifyState: .notFoundAnywhere(
                        run: PreviewData.identifyRunNothingFound
                    ),
                    signals: PreviewData.settledSignals,
                    searchFailure: libraryFailure
                ),
                openSection: .search
            ),
        ]
    }

    /// Why each failed read's row could not read the library.
    private static let libraryFailure = DisplayError(
        BridgeError.Diagnostic(
            category: .database,
            detail: "the library is locked"
        )
    )

    /// Both catalogs did not answer.
    private static let failureLines = BridgeFailureLines(
        all: [
            BridgeCatalogFailure(source: .discogs, failure: .timeout),
            BridgeCatalogFailure(source: .musicBrainz, failure: .timeout),
        ],
        pickFailures: nil,
        missingSearches: []
    )

    private static func findOnlineScene(
        _ id: String,
        height: CGFloat,
        state: @autoclosure @escaping () throws -> ImportSearchState,
        showsDiscogsBar: Bool = false,
        openSection: FindOnlineSection = .automatic,
        showsNarrowedOut: Bool = false
    ) -> ShotScene {
        component(
            id,
            width: 842,
            height: height,
            images: PreviewData.artImageStore()
        ) {
            findOnline(
                height: height,
                state: try state(),
                showsDiscogsBar: showsDiscogsBar,
                openSection: openSection,
                showsNarrowedOut: showsNarrowedOut
            )
        }
    }

    /// The pane at the height its board draws, which is the board's content.
    private static func findOnline(
        height: CGFloat,
        state: ImportSearchState = PreviewData.searchStateNotFound,
        showsDiscogsBar: Bool = true,
        keepsOwnDraft: Bool = true,
        openSection: FindOnlineSection = .automatic,
        showsNarrowedOut: Bool = false,
        atContentHeight: Bool = false
    ) -> some View {
        importStores(
            MacFindOnline.preview(
                state: state,
                openSection: openSection,
                showsDiscogsBar: showsDiscogsBar,
                keepsOwnDraft: keepsOwnDraft,
                showsNarrowedOut: showsNarrowedOut
            )
            .frame(width: 842)
            // The app's window never makes the pane as short as its content,
            // and a pane that short cuts the Discogs bar's words.
            .fixedSize(horizontal: false, vertical: atContentHeight)
            .frame(height: height, alignment: .top)
            // The import pane's surface, which the board draws under it.
            .background(Theme.surface)
        )
    }
}
