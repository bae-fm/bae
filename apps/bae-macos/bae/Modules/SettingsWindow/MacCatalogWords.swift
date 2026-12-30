import BaeKit
import Foundation

/// The paragraphs that say what each catalog is, in Import settings, with the
/// links they hold.
enum MacCatalogWords {
    /// What a catalog is, under the list of our mirror and its own service.
    static func besideItsMirror(_ catalog: BridgeLookupCatalog)
        -> AttributedString
    {
        switch catalog {
        case .musicBrainz:
            musicBrainz
        case .discogs:
            AttributedString(
                localized:
                    "[Discogs](https://www.discogs.com) is a music database with detailed release info. discogs.com needs a [free API key](https://www.discogs.com/settings/developers), which bae keeps in this Mac’s keychain."
            )
        }
    }

    /// What a catalog is, under the switches of a build with no mirrors.
    static func alone(_ catalog: BridgeLookupCatalog) -> AttributedString {
        switch catalog {
        case .musicBrainz:
            musicBrainz
        case .discogs:
            AttributedString(
                localized:
                    "[Discogs](https://www.discogs.com) is a music database with detailed release info. To connect, [get your free API key](https://www.discogs.com/settings/developers). bae keeps your key in this Mac’s keychain."
            )
        }
    }

    private static var musicBrainz: AttributedString {
        AttributedString(
            localized:
                "[MusicBrainz](https://musicbrainz.org) is an open music database that anyone can add to and edit. It needs no account or key."
        )
    }
}
