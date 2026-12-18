import BaeKit
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// The people the merge board's finder finds.
    static var mergeCandidates: [BridgeMergeCandidate] {
        [
            mergeCandidate(
                "Mara Quil",
                picture: nil,
                sections: [role("Guitar"), role("Producer")]
            ),
            mergeCandidate(
                "Mara Quill Quartet",
                picture: cover("Mara Quill Quartet"),
                sections: [.albums]
            ),
        ]
    }

    static func role(_ name: String) -> BridgePersonSectionKind {
        .role(
            heading: .word(name),
            role: BridgePersonRoleKey(
                role: name.lowercased(),
                roleWords: nil
            )
        )
    }

    private static func mergeCandidate(
        _ name: String,
        picture: BridgeImageRef?,
        sections: [BridgePersonSectionKind]
    ) -> BridgeMergeCandidate {
        BridgeMergeCandidate(
            found: BridgeArtistSearchResult(
                artist: BridgeExistingPerson(
                    personId: name,
                    name: name,
                    sortName: nil,
                    musicbrainzArtistId: nil,
                    discogsArtistId: nil
                ),
                image: picture,
                matchedOtherName: nil,
                says: nil
            ),
            sections: sections
        )
    }
}
