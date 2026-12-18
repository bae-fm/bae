import BaeKit
import FakeCore

@testable import baeGridTestSupport

/// The library the Library's view-switch tests host: eighty artists, eighty
/// composers and the stock albums, with each of the three reads answering
/// rows, nothing or a failure.
extension LibraryModeScrollTests {
    static let artistsByName = BridgeAlbumsList.artists(
        sort: [.init(field: .name, direction: .ascending)]
    )
    static let composersByName = BridgeAlbumsList.composers(
        sort: [.init(field: .name, direction: .ascending)]
    )

    static func people(_ kind: String) -> [String] {
        (0..<80).map { "\(kind) \($0)" }
    }

    static func artists() -> [BridgeArtistSummary] {
        people("Artist")
            .map { name in
                BridgeArtistSummary(
                    personId: name,
                    name: name,
                    countLine: BridgeCountLabel(
                        key: "core.library.album_count",
                        count: 1
                    ),
                    image: nil
                )
            }
    }

    static func composers() -> [BridgeComposerSummary] {
        people("Composer")
            .map { name in
                BridgeComposerSummary(
                    personId: name,
                    name: name,
                    countLine: BridgeCountLabel(
                        key: "core.library.work_count",
                        count: 1
                    ),
                    image: nil
                )
            }
    }

    /// What one of the library's reads answers.
    enum ListRead: CaseIterable {
        case listed
        case empty
        case unreadable
    }

    private nonisolated static let busy = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "The library file is busy."
    )

    static func library(
        composers composersRead: ListRead = .listed,
        albums albumsRead: ListRead = .listed
    ) -> FakeAppHandle {
        let people = FakePeopleState(
            artists: artists(),
            composers: composersRead == .listed ? composers() : []
        )
        let rows =
            albumsRead == .listed
            ? HostedAlbumGrid.albums.prefix(4)
                .map {
                    BridgeAlbumAppearance(
                        album: $0,
                        primaryReleaseUnplayable: false,
                        displayArtistLine: $0.artistLine
                    )
                } : []
        return FakeAppHandle(
            albumRows: rows,
            browseFailure: { list in
                switch list {
                case .albumGrid: albumsRead == .unreadable ? busy : nil
                case .composers: composersRead == .unreadable ? busy : nil
                case .artists: nil
                }
            },
            people: people
        )
    }
}
