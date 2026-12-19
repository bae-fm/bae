import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosLinkedRecords`: one record linked with the other catalog offering
    /// Link, and a record of every catalog.
    static let iosLinkedRecordsScenes: [ShotScene] = [
        component("ios.component.linked-records.one-record") {
            IosLinkedRecords(
                records: [discogs],
                unlinked: [.musicBrainz],
                open: { _ in },
                link: { _ in }
            )
        },
        component("ios.component.linked-records.every-catalog-linked") {
            IosLinkedRecords(
                records: [discogs, musicBrainz],
                unlinked: [],
                open: { _ in },
                link: { _ in }
            )
        },
    ]

    private static var discogs: BridgeLinkedRecord {
        BridgeLinkedRecord(
            catalog: .discogs,
            recordId: "284731",
            url: "https://www.discogs.com/artist/284731"
        )
    }

    private static var musicBrainz: BridgeLinkedRecord {
        BridgeLinkedRecord(
            catalog: .musicBrainz,
            recordId: "7d1c0e52",
            url: "https://musicbrainz.org/artist/7d1c0e52"
        )
    }
}
