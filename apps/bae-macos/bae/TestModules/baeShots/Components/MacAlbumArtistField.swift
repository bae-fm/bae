import BaeKit
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    public static let macAlbumArtistFieldScenes: [ShotScene] = [
        albumArtistFieldScene(
            "mac.component.album-artist-field.library-artist",
            artist: .own(
                field: PreviewData.boardLibraryArtists("Mara Quill")
            )
        ),
        albumArtistFieldScene(
            "mac.component.album-artist-field.new-artist",
            artist: .own(field: newArtists)
        ),
        albumArtistFieldScene(
            "mac.component.album-artist-field.new-artists",
            artist: .own(field: oneOfTwoNew)
        ),
        albumArtistFieldScene(
            "mac.component.album-artist-field.no-artist",
            artist: .empty
        ),
        albumArtistFieldScene(
            "mac.component.album-artist-field.secondary",
            artist: .own(
                field: PreviewData.boardLibraryArtists("Mara Quill")
            ),
            secondary: true
        ),
        albumArtistFieldScene(
            "mac.component.album-artist-field.column",
            artist: .own(
                field: PreviewData.boardLibraryArtists("Mara Quill")
            ),
            column: true
        ),
        albumArtistFieldScene(
            "mac.component.album-artist-field.inherited",
            artist: .albumArtist,
            column: true
        ),
        albumArtistFieldScene(
            "mac.component.album-artist-field.column-with-no-artist",
            artist: .empty,
            placeholder: "Artist",
            column: true
        ),
        albumArtistFieldScene(
            "mac.component.album-artist-field.turned-off",
            artist: .own(
                field: PreviewData.boardLibraryArtists("Mara Quill")
            ),
            off: true
        ),
    ]

    /// Mara Quill, who the library has, with Juno Vale, who is new.
    private static var oneOfTwoNew: BridgeArtistField {
        BridgeArtistField(
            standing: .someNew(count: 1),
            credits: PreviewData.boardLibraryArtists("Mara Quill").credits + [
                BridgeStandingCredit(
                    credited: PreviewData.artistCredit("Juno Vale"),
                    standing: .new(suggested: nil)
                )
            ]
        )
    }

    /// One `MacAlbumArtistField`: on a header line as wide as its value, or
    /// (`column`) filling a 240pt table column; `secondary` is the album
    /// identity's text, and `off` turns the field off, as a form around it
    /// does.
    private static func albumArtistFieldScene(
        _ id: String,
        artist: BridgeTrackArtistDisplay,
        placeholder: String = "Album artist",
        secondary: Bool = false,
        column: Bool = false,
        off: Bool = false
    ) -> ShotScene {
        component(
            id,
            width: column ? 240 : 284,
            height: 40
        ) {
            importStores(
                MacAlbumArtistField(
                    artist: artist,
                    placeholder: placeholder,
                    width: column ? .column : .value,
                    artistSearch: artistSearch(),
                    onChange: { _ in }
                )
                .themeText(.body)
                .foregroundStyle(
                    secondary ? Theme.textSecondary : Theme.textPrimary
                )
                .frame(width: column ? 240 : 284, alignment: .leading)
                .disabled(off)
            )
        }
    }
}
