import BaeKit
import SwiftUI

@testable import LibraryBrowse
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MergePreview`, as its preview draws the merge of two people.
    public static var mergePreviewScenes: [ShotScene] {
        [
            component(
                "mac.component.merge-preview.two-people",
                width: 420,
                height: 340,
                images: coverStore()
            ) {
                MergePreview(preview: twoPeople, keptName: "Mara Quill")
                    .frame(width: 420)
            }
        ]
    }

    /// Mara Quill and the spelling Mara Quil, and the page they become.
    private static var twoPeople: BridgeMergePreview {
        func person(
            _ name: String,
            picture: BridgeImageRef?,
            sections: [BridgeMergeSection]
        ) -> BridgeMergePerson {
            BridgeMergePerson(
                head: BridgePersonHead(
                    personId: name,
                    name: name,
                    picture: picture,
                    alsoKnownAs: nil,
                    linked: [],
                    unlinked: []
                ),
                sections: sections
            )
        }
        func section(
            _ kind: BridgePersonSectionKind,
            _ count: UInt64
        ) -> BridgeMergeSection {
            BridgeMergeSection(kind: kind, count: count)
        }
        func role(_ name: String) -> BridgePersonSectionKind {
            .role(
                heading: .word(name),
                role: BridgePersonRoleKey(
                    role: name.lowercased(),
                    roleWords: nil
                )
            )
        }
        let guitar = role("Guitar")
        let producer = role("Producer")
        return BridgeMergePreview(
            first: person(
                "Mara Quill",
                picture: cover("Mara Quill"),
                sections: [
                    section(.albums, 24), section(.works, 31),
                    section(guitar, 14),
                ]
            ),
            second: person(
                "Mara Quil",
                picture: nil,
                sections: [section(guitar, 1), section(producer, 1)]
            ),
            merged: BridgeMergedPage(
                picture: cover("Mara Quill"),
                sections: [
                    section(.albums, 24), section(.works, 31),
                    section(guitar, 15), section(producer, 1),
                ]
            )
        )
    }
}
