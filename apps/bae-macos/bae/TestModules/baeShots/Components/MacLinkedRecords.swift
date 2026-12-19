import AppKit
import BaeKit
import BaeKitStore
import SwiftUI

@testable import LibraryBrowse
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import baeTestSupport

extension ShotScene {
    /// `MacLinkedRecords`, one shot for each row of its preview.
    public static let macLinkedRecordsScenes: [ShotScene] = [
        linkedRecords(
            "mac.component.linked-records.one-record",
            linked: [linkedRecord(.discogs, "284731")],
            unlinked: [.musicBrainz]
        ),
        linkedRecords(
            "mac.component.linked-records.every-catalog-linked",
            linked: [
                linkedRecord(.discogs, "284731"),
                linkedRecord(.musicBrainz, "7d1c0e52"),
            ],
            unlinked: []
        ),
    ]

    private static func linkedRecord(
        _ catalog: BridgeLookupCatalog,
        _ recordId: String
    ) -> BridgeLinkedRecord {
        BridgeLinkedRecord(
            catalog: catalog,
            recordId: recordId,
            url: "https://example.com/\(recordId)"
        )
    }

    private static func linkedRecords(
        _ id: String,
        linked: [BridgeLinkedRecord],
        unlinked: [BridgeLookupCatalog]
    ) -> ShotScene {
        component(id, width: 842, height: 70) {
            MacLinkedRecords(
                personId: "Juno Vale",
                head: BridgePersonHead(
                    personId: "Juno Vale",
                    name: "Juno Vale",
                    picture: nil,
                    alsoKnownAs: nil,
                    linked: linked,
                    unlinked: unlinked
                )
            )
            .frame(width: 560, alignment: .leading)
            .environment(UiStore())
            .environment(BugReports.recording())
        }
    }
}
