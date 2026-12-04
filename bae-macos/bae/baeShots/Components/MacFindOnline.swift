import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    static let macFindOnlineScenes: [ShotScene] = [
        component(
            "mac.component.find-online.default",
            width: 842,
            height: 340,
            images: PreviewData.artImageStore()
        ) {
            findOnline(height: 340)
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
                        groups: [],
                        agreements: [:],
                        narrowedOutCount: 0
                    ),
                    signals: PreviewData.settledSignals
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
                        groups: [],
                        agreements: [:],
                        narrowedOutCount: 0,
                        offersSharedAlbum: false
                    ),
                    signals: PreviewData.settledSignals
                ),
                atContentHeight: true
            )
        },
        component(
            "mac.component.find-online.error",
            width: 842,
            height: 200,
            images: PreviewData.artImageStore()
        ) {
            findOnline(
                height: 200,
                state: PreviewData.searchState(
                    identifyState: .error(
                        failure: BridgeInternalFailure(
                            detail: "checking the library: the store is locked"
                        )
                    ),
                    signals: PreviewData.settledSignals
                ),
                showsDiscogsBar: false,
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
            height: 300,
            state: PreviewData.searchStateFoundExact
        ),
        findOnlineScene(
            "mac.component.find-online.queued",
            height: 200,
            state: PreviewData.searchState(identifyState: .queued)
        ),
        findOnlineScene(
            "mac.component.find-online.no-signals",
            height: 260,
            state: PreviewData.searchStateNoSignals
        ),
        findOnlineScene(
            "mac.component.find-online.awaiting-a-catalog-number",
            height: 260,
            state: PreviewData.searchStateAwaitingCatalog
        ),
        findOnlineScene(
            "mac.component.find-online.failure-lines",
            height: 300,
            state: PreviewData.searchState(
                identifyState: .failed(
                    run: PreviewData.identifyRunNothingFound,
                    failureLines: failureLines,
                    groups: [],
                    agreements: [:],
                    narrowedOutCount: 0,
                    offersSharedAlbum: false
                ),
                signals: PreviewData.settledSignals
            )
        ),
        findOnlineScene(
            "mac.component.find-online.failure-lines-no-band",
            height: 240,
            state: PreviewData.searchStateFailedWithoutRun
        ),
        findOnlineScene(
            "mac.component.find-online.error",
            height: 200,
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
            height: 160,
            state: ImportSearchState(
                identifyState: nil,
                error: nil,
                search: nil,
                loadingPick: nil,
                isImporting: false,
                signals: nil,
                needsYou: nil
            )
        ),
        findOnlineScene(
            "mac.component.find-online.collapsed-nothing-found",
            height: 300,
            state: PreviewData.searchStateNotFound,
            openSection: .search
        ),
        findOnlineScene(
            "mac.component.find-online.collapsed-no-signals",
            height: 300,
            state: PreviewData.searchStateNoSignals,
            openSection: .search
        ),
        findOnlineScene(
            "mac.component.find-online.set-aside-closed",
            height: 400,
            state: setAsideState(narrowedOutCount: 3)
        ),
        findOnlineScene(
            "mac.component.find-online.set-aside-shown",
            height: 400,
            state: setAsideState(narrowedOutCount: 1),
            showsNarrowedOut: true
        ),
        findOnlineScene(
            "mac.component.find-online.sole-match-no-tracks",
            height: 400,
            state: PreviewData.searchStateSoleUnchecked
        ),
        findOnlineScene(
            "mac.component.find-online.sole-match-being-read",
            height: 400,
            state: PreviewData.searchStateReadingPick
        ),
        findOnlineScene(
            "mac.component.find-online.search-reading-artwork",
            height: 300,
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
                )
            ),
            openSection: .search
        ),
    ]

    /// One album with a pressing offered and one set aside, as the set-aside
    /// boards draw it.
    private static func setAsideState(
        narrowedOutCount: UInt32
    ) -> ImportSearchState {
        PreviewData.searchState(
            identifyState: .found(
                run: PreviewData.identifyRunFound,
                groups: [PreviewData.searchGroupExactWithSetAside],
                trackCount: 11,
                agreements: PreviewData.searchAgreementsExact,
                narrowedOutCount: narrowedOutCount,
                folderCheck: nil,
                offersSharedAlbum: false
            ),
            signals: PreviewData.settledSignals
        )
    }

    /// Both catalogs did not answer.
    private static let failureLines = BridgeFailureLines(
        all: [
            .discId(failure: .timeout),
            .barcode(source: .discogs, failure: .timeout),
        ],
        pickFailures: nil,
        missingSearches: []
    )

    private static func findOnlineScene(
        _ id: String,
        height: CGFloat,
        state: ImportSearchState,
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
                state: state,
                showsDiscogsBar: false,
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
