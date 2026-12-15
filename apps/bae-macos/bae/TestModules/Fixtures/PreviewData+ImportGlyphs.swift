import BaeKit
import Foundation

@testable import MacServices

/// The fixture of a candidate row whose draft was read from a catalog record.
extension PreviewData {
    private static func glyphCandidate(_ name: String) -> Candidate {
        importTabFolder(path: name, name: name)
    }

    private static let glyphSummary = BridgeAlbumLine.titleAndPeople(
        title: "Album Title Fifteen",
        artistLine: .named("Artist Name")
    )

    /// The draft was read from a catalog record.
    public static let triageRowReadFromRecord = triageRow(
        for: glyphCandidate("Release Folder Fifteen"),
        placement: .pending,
        cover: .local(file: previewArtFile("Front.png")),
        metadataProvenance: .externalRelease(
            record: BridgeLookupRef(catalog: .musicBrainz, key: "rel-paired")
        ),
        reading: .identified(
            album: glyphSummary,
            records: identifiedFromBothCatalogs
        )
    )
}
