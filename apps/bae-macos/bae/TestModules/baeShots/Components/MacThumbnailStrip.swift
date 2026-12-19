import AppKit
import BaeKit
import BaeKitServices
import SwiftUI

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacThumbnailStrip` of a release's pictures from its four sources, on
    /// the first: with every catalog's list stored, and with none.
    public static let macThumbnailStripScenes: [ShotScene] = [
        thumbnailStrip(
            "mac.component.thumbnail-strip.first",
            groups: stripSources()
        ),
        thumbnailStrip(
            "mac.component.thumbnail-strip.spread-shown",
            groups: stripSources(),
            current: "Your files/booklet.jpg"
        ),
        thumbnailStrip(
            "mac.component.thumbnail-strip.cover-from-a-catalog",
            groups: stripSources(),
            current: "Cover Art Archive/Front"
        ),
        thumbnailStrip(
            "mac.component.thumbnail-strip.pictures-loading",
            groups: stripSources(loading: true),
            current: "Cover Art Archive/Front",
            images: pendingStripImages(),
            pending: true
        ),
        thumbnailStrip(
            "mac.component.thumbnail-strip.no-stored-list",
            groups: releaseStripFiles + [
                LightboxGroup(
                    title: "Cover Art Archive",
                    items: [],
                    waiting: true
                ),
                LightboxGroup(title: "Discogs", items: [], waiting: true),
            ]
        ),
    ]

    /// The release's own pictures and its catalogs' lists. While `loading`,
    /// the pictures of the catalogs that the shown one does not belong to
    /// are still being fetched.
    private static func stripSources(
        loading: Bool = false
    ) -> [LightboxGroup<LightboxItem>] {
        releaseStripFiles + [
            stripGroup(
                "Cover Art Archive",
                ["Front", "Back"],
                fetched: loading ? ["Front"] : nil
            ),
            stripGroup(
                "Discogs",
                ["Front", "Back", "Booklet"],
                fetched: loading ? [] : nil
            ),
        ]
    }

    /// The release's own pictures: its image files and its embedded ones.
    private static var releaseStripFiles: [LightboxGroup<LightboxItem>] {
        [
            stripGroup(
                "Your files",
                ["front.jpg", "back.jpg", "booklet.jpg", "disc.jpg"]
            ),
            stripGroup("Embedded", ["Front", "Back"]),
        ]
    }

    /// The source named `title` and its pictures, each drawing the release's
    /// picture of what its name says it shows.
    private static func stripGroup(
        _ title: String,
        _ names: [String],
        fetched: [String]? = nil
    ) -> LightboxGroup<LightboxItem> {
        LightboxGroup(
            title: title,
            items: names.map { name in
                let kind = ["back", "booklet", "disc"]
                    .first { name.lowercased().hasPrefix($0) }
                var art =
                    kind.map { "Low Tide Hours \($0)" } ?? "Low Tide Hours"
                if let fetched, !fetched.contains(name) {
                    art = pendingPrefix + art
                }
                return LightboxItem(
                    id: "\(title)/\(name)",
                    label: name,
                    image: .libraryImage(cover(art))
                )
            }
        )
    }

    /// What a picture's id starts with while its fetch has not answered.
    private nonisolated static let pendingPrefix = "pending "

    /// A store whose pictures that start with `pendingPrefix` never arrive.
    private static func pendingStripImages() -> ImageStore {
        ImageStore(
            fetchLibraryImageBytes: { image, _ in
                if image.id.hasPrefix(pendingPrefix) {
                    try await Task.sleep(for: .seconds(3600))
                }
                return try BoardArtwork.data(named: image.id)
            }
        )
    }

    private static func thumbnailStrip(
        _ id: String,
        groups: [LightboxGroup<LightboxItem>],
        current: String? = nil,
        images: ImageStore = coverStore(),
        pending: Bool = false
    ) -> ShotScene {
        let current = current ?? groups[0].items[0].id
        return component(
            id,
            width: 560,
            height: 90,
            images: pending ? nil : images,
            // A store with pictures that never arrive is never idle: the
            // strip is ready once it has asked for them.
            isReady: { !pending || images.unansweredImages > 0 },
            view: { strip(groups: groups, current: current, images: images) }
        )
    }

    private static func strip(
        groups: [LightboxGroup<LightboxItem>],
        current: String,
        images: ImageStore
    ) -> some View {
        MacThumbnailStrip(
            groups: groups,
            current: current,
            onSelect: { _ in },
            onClickBeside: {}
        ) { item in
            Artwork(
                content: item.image,
                contentMode: .fit,
                pointSize: 2 * MacThumbnailStripLayout.thumbnailHeight,
                cornerRadius: nil,
                turn: item.id == current
                    ? .focused : .visible,
                pulsesWhileLoading: true
            )
        }
        // The board's strip sits at the top of its cell.
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(Theme.backdrop)
        .environment(images)
    }
}
