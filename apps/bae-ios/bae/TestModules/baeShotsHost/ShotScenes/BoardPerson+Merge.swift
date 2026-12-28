import BaeKit

/// The pages the merge boards draw.
extension BoardPerson {
    /// Mara Quill as the merge boards draw her page: a guitarist, with the
    /// first rows of her albums and works, before the merge with the Mara
    /// Quil who produced.
    static let maraGuitarist = page(
        "Mara Quill",
        maraMergeContent(
            guitar: [
                BoardLibrary.album("Copper Sky", "Odile Fen", 1972),
                BoardLibrary.album("Glass Harbor", "Ines Varga Trio", 1959),
            ],
            guitarCount: 22,
            guitarHeld: 14,
            producer: []
        )
    )

    /// Mara Quill's page after the merge: the other Mara Quil is a name her
    /// credits print, and her page has the guitar and producer sections of
    /// both.
    static let maraMerged = page(
        "Mara Quill",
        maraMergeContent(
            guitar: [
                BoardLibrary.album("Harbor Bells", "Ines Varga Trio", 1988),
                BoardLibrary.album("Copper Sky", "Odile Fen", 1972),
                BoardLibrary.album("Glass Harbor", "Ines Varga Trio", 1959),
            ],
            guitarCount: 23,
            guitarHeld: 15,
            producer: [BoardLibrary.album("Harbor Bells", "Ines Varga Trio", 1988)],
            alsoKnownAs: [BridgeOtherName(key: "mara-quil", name: "Mara Quil")]
        )
    )

    private static func maraMergeContent(
        guitar: [BridgeAlbumAppearance],
        guitarCount: Int,
        guitarHeld: Int,
        producer: [BridgeAlbumAppearance],
        alsoKnownAs: [BridgeOtherName]? = nil
    ) -> Content {
        var roles = [("Guitar", guitar)]
        var roleCounts = ["Guitar": guitarCount]
        if !producer.isEmpty {
            roles.append(("Producer", producer))
        }
        return Content(
            bio:
                "Mara Quill is a singer, guitarist and songwriter who has made records for more than forty years, alone, with her quartet and with the Northlight String Quartet. She writes most of her songs on a guitar she bought second-hand as a student, and records them in a few takes. Her live shows mix new songs with old ones, and she is known for rewriting a verse on the night. She has produced records for younger singers, and she keeps a small label that releases one album a year, always on vinyl first.",
            links: [junoSites[0], junoSites[1], junoSites[3], junoSites[4], junoSites[9]],
            albums: [
                BoardLibrary.album("Driftwood", "Mara Quill", 1972),
                BoardLibrary.album("Northbound", "Mara Quill", 1974),
                BoardLibrary.album("Field Recordings", "Mara Quill", 1979),
            ],
            works: [
                Work(title: "Harbor Lights", cover: "Low Tide Hours"),
                Work(title: "Night Ferry", cover: "Low Tide Hours"),
            ],
            albumCount: 41,
            albumsHeld: 24,
            workCount: 58,
            worksHeld: 31,
            roleCounts: roleCounts,
            rolesHeld: ["Guitar": guitarHeld],
            alsoKnownAs: alsoKnownAs,
            roles: roles
        )
    }
}
