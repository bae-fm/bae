/// Which picture of the design system's artwork a board draws for a scan, a
/// catalog's image of an album or a person, shared by the Mac and iPhone shot
/// fixtures so that both draw what the design system draws.
enum BoardScan {
    /// A person no picture of the set stands for.
    struct NoPersonPicture: Error, CustomStringConvertible {
        let person: String
        var description: String {
            "the artwork set has no picture for the person \(person)"
        }
    }

    /// The picture of the set that the boards draw for a person, as the set
    /// has no pictures named for people. A person with no picture fails the
    /// shot, where a cover without one draws a gradient.
    static func personPicture(
        named name: String,
        in titles: Set<String>
    ) throws -> String {
        let picture =
            ["Ana": "Ines Hart", "Ben": "Oren Lusk", "Mara": "Mara Quill"][name]
            ?? name
        guard titles.contains(picture) else {
            throw NoPersonPicture(person: name)
        }
        return picture
    }

    /// The picture for the image named `name` of `album`: the album's own
    /// back, disc or booklet when a word of `name` says it shows one and
    /// `titles` has it, and its cover otherwise. A whole word says so, so a
    /// source's name such as Discogs says nothing.
    static func picture(
        named name: String,
        of album: String,
        in titles: Set<String>
    ) -> String {
        let words = Set(
            name.lowercased().split { !$0.isLetter }.map(String.init)
        )
        func says(_ any: Set<String>) -> Bool { !words.isDisjoint(with: any) }
        let kind =
            if says(["booklet", "liner"]) {
                " booklet"
            }
            else if says(["disc", "medium"]) {
                " disc"
            }
            else if says(["back", "tray", "spine", "inlay"]) {
                " back"
            }
            else {
                ""
            }
        return titles.contains(album + kind) ? album + kind : album
    }
}
