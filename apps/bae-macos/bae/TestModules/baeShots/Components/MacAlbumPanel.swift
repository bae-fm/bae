import AppKit
import BaeKit
import BaeKitStore
import BaeKitViews
import FakeCore
import SwiftUI
import baeTestSupport

@testable import AlbumPage
@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacAlbumPanel` for "Low Tide Hours", the first track playing: at
    /// rest, with a CD and an LP, rated by the person and by Ana, rated under the Heart and None systems, on another
    /// Mac's disk, with no cover, and showing data from Discogs.
    public static let macAlbumPanelScenes: [ShotScene] = [
        albumPanel("mac.component.album-panel.resting", detail: panelDetail()),
        albumPanel(
            "mac.component.album-panel.two-releases",
            detail: panelDetail(releases: ["CD", "LP"], currentReleaseIndex: 0)
        ),
        albumPanel(
            "mac.component.album-panel.rated",
            detail: panelDetail(rating: ratedByYouAndAna)
        ),
        albumPanel(
            "mac.component.album-panel.heart-system",
            detail: panelDetail(rating: heartedByYouAndAna)
        ),
        albumPanel(
            "mac.component.album-panel.none-system",
            detail: panelDetail(rating: .hidden)
        ),
        albumPanel(
            "mac.component.album-panel.unplayable",
            detail: panelDetail(playability: onAnasMac)
        ),
        albumPanel(
            "mac.component.album-panel.unplayable-hovered",
            detail: panelDetail(playability: onAnasMac),
            height: 508,
            showsUnplayableHelp: true
        ),
        albumPanel(
            "mac.component.album-panel.no-cover",
            detail: panelDetail(covered: false)
        ),
        albumPanel(
            "mac.component.album-panel.discogs-notice",
            detail: panelDetail(discogsPage: boardDiscogsPage)
        ),
    ]

    /// The album the panel and the track list draw: "Low Tide Hours" on a
    /// release named `name`, one track.
    private static func panelRelease(
        id: String,
        name: String,
        medium: BridgeMedium,
        covered: Bool,
        playability: BridgeReleasePlayability
    ) -> BridgeRelease {
        var release = PreviewData.boardAlbumDetail().releases[0]
        let facts = BridgePressingFacts(
            area: .country(code: "US"),
            media: PreviewData.media(medium),
            status: nil,
            packaging: nil,
            discogsDetails: []
        )
        release.id = id
        release.name = .named(name: name)
        release.mediaTerms = bridgeMediaTerms(media: facts.media)
        release.pressingDetails = bridgePressingDetails(facts: facts)
        release.editionTerms = bridgeEditionTerms(
            year: nil,
            labels: [
                BridgeEditionLabel(
                    name: "Harbor Records",
                    catalogNumbers: ["HR-1042"]
                )
            ],
            area: facts.area
        )
        release.totalDuration = .minutesOnly(minutes: 52)
        release.cover = covered ? cover("Low Tide Hours") : nil
        release.playability = playability
        return release
    }

    /// The tracks of a panel release, by side, each rated `rating`.
    private static func panelTrackGroups(
        rating: BridgeTrackRating,
        playing: Bool
    ) -> [BridgeTrackGroup] {
        var track = browseTrack(
            "a1",
            "Harbor Lights",
            position: "1",
            minutes: 4,
            seconds: 32
        )
        track.rating = rating
        if playing {
            track.current = .playing
        }
        return [
            BridgeTrackGroup(
                heading: nil,
                tracks: [track],
                totalDuration: nil,
                secondColumnStart: nil
            )
        ]
    }

    /// "Low Tide Hours" with one release per name in `releases`, the one at
    /// `shown` showing; the first is a CD, the others LPs.
    static func panelDetail(
        releases names: [String] = ["CD"],
        shown: Int = 0,
        currentReleaseIndex: Int? = nil,
        rating: BridgeAlbumRating = .stars(mine: nil, raters: nil),
        playability: BridgeReleasePlayability = .playable,
        year: Int32? = 1992,
        covered: Bool = true,
        discogsPage: URL? = nil
    ) -> AlbumDetail {
        var detail = PreviewData.boardAlbumDetail()
        // The tracks follow the album's system: one system for both.
        let tracksRating: BridgeTrackRating =
            switch rating {
            case .hidden: .hidden
            case .stars: .stars(mine: nil)
            case .heart: .heart(hearted: false)
            }
        let releases = names.enumerated()
            .map { index, name in
                var release = panelRelease(
                    id: "rel-\(index)",
                    name: name,
                    medium: index == 0 ? .cd : .vinyl,
                    covered: covered,
                    playability: playability
                )
                release.discogsPage = discogsPage
                return release
            }
        detail.album.year = year
        detail.album.cover = covered ? cover("Low Tide Hours") : nil
        detail.releases = releases
        detail.releaseTrackGroups = releases.indices.map { index in
            panelTrackGroups(
                rating: tracksRating,
                playing: index == (currentReleaseIndex ?? shown)
            )
        }
        detail.rating = rating
        let page = detail.showing(chosenReleaseId: "rel-\(shown)").page
        var choices = page.choices
        if let currentReleaseIndex {
            choices.releases[currentReleaseIndex].holdsCurrentTrack = true
        }
        return AlbumDetail(
            page: AlbumPageValue(
                head: page.head,
                choices: choices,
                release: page.release,
                trackList: page.trackList
            ),
            reportingTo: .recording()
        )
    }

    private static func albumPanel(
        _ id: String,
        detail: AlbumDetail,
        height: CGFloat = 480,
        showsUnplayableHelp: Bool = false
    ) -> ShotScene {
        component(
            id,
            width: 804,
            height: height,
            images: browsePanelImages
        ) {
            MacAlbumPanel(
                detail: detail,
                onBrowseImages: {},
                onSelectRelease: { _ in },
                onClose: {},
                onOpenArtist: { _ in },
                onPlay: {},
                onShowDetails: {},
                onShuffle: {},
                onPlayFromTrack: { _ in },
                onTogglePlayPause: {},
                onAddNext: { _ in },
                onAddToQueue: { _ in },
                onAddNextAlbum: {},
                onAddAlbumToQueue: {},
                onEdit: {},
                onOpenStorage: {},
                onExportRelease: {},
                onSaveReleaseAs: {},
                onSetPrimaryRelease: {},
                onDeleteRelease: {},
                onDeleteAlbum: {},
                onExportTrack: { _ in },
                onRateAlbum: { _ in },
                onRateTrack: { _, _ in },
                onSetAlbumHearted: { _ in },
                onSetTrackHearted: { _, _ in },
                showsUnplayableHelp: showsUnplayableHelp
            )
            // The shot's art store goes in under the preview environment,
            // which sets a stub one that would hide it.
            .environment(browsePanelImages)
            .albumDetailPreviewEnvironment()
            // The board's panel shadow is 0 18px 28px, which the album grid
            // draws under its detail's slot in the app.
            .background {
                ShadowedFace(
                    cornerRadius: ThemeRadius.panel,
                    blur: ThemeShadow.panelBlur,
                    offset: ThemeShadow.panelOffset
                )
            }
        }
    }

    /// The person and Ana, who rated an album.
    static let youAndAnaRaters: [BridgeRater] = [
        .you, .member(name: "Ana", stars: .five),
    ]

    /// Four stars from the person, and Ana's five.
    static let ratedByYouAndAna = BridgeAlbumRating.stars(
        mine: .four,
        raters: youAndAnaRaters
    )

    /// A heart from the person, and Ana's.
    static let heartedByYouAndAna = BridgeAlbumRating.heart(
        hearted: true,
        hearters: [.you, .member(name: "Ana")]
    )

    /// A release whose audio is on Ana's Mac.
    static let onAnasMac = BridgeReleasePlayability.onOtherDevice(
        device: .active(name: "Ana’s Mac")
    )

    private static let browsePanelImages = coverStore()
}
