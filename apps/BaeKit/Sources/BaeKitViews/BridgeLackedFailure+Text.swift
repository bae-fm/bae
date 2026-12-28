import BaeKit
import SwiftUI

extension BridgeLackedFailure {
    /// Why the page of an album the library lacks has no tracks or credits of
    /// it. `catalog` names the catalog that failed.
    public func albumLine(catalog: String) -> Text {
        switch self {
        case .unreachable:
            Text(
                "bae cannot reach \(catalog), so there are no tracks or credits yet.",
                tableName: "Person",
                bundle: .baeKit
            )
        case .needsKey, .keyRefused:
            discogsKeyLine
        case .noRecord:
            Text(
                "\(catalog) has no record of this album, so there are no tracks or credits.",
                tableName: "Person",
                bundle: .baeKit
            )
        case .unreadable:
            Text(
                "bae could not read this album from \(catalog), so there are no tracks or credits.",
                tableName: "Person",
                bundle: .baeKit
            )
        }
    }

    /// Why the page of a work the library lacks has no credits or parts of it.
    /// `catalog` names the catalog that failed.
    public func workLine(catalog: String) -> Text {
        switch self {
        case .unreachable:
            Text(
                "bae cannot reach \(catalog), so there are no credits or parts yet.",
                tableName: "Person",
                bundle: .baeKit
            )
        // MusicBrainz takes no key, so only a Discogs page meets these.
        case .needsKey, .keyRefused:
            discogsKeyLine
        case .noRecord:
            Text(
                "\(catalog) has no record of this work, so there are no credits or parts.",
                tableName: "Person",
                bundle: .baeKit
            )
        case .unreadable:
            Text(
                "bae could not read this work from \(catalog), so there are no credits or parts.",
                tableName: "Person",
                bundle: .baeKit
            )
        }
    }

    /// What both pages say of a Discogs key that is missing or refused.
    private var discogsKeyLine: Text {
        // A phone stores no Discogs key and has no import settings. What a
        // computer reads of the album syncs to the phone's page.
        #if os(iOS)
            Text(
                "bae on this phone has no Discogs API key. Open this page in bae on a computer that has one.",
                tableName: "Person",
                bundle: .baeKit
            )
        #else
            if self == .needsKey {
                Text(
                    verbatim: BridgeErrorCategory.discogsKeyMissing
                        .localizedLine
                )
            }
            else {
                Text(
                    "Discogs refused the API key. Change it in import settings.",
                    tableName: "Person",
                    bundle: .baeKit
                )
            }
        #endif
    }
}
