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
    /// back, disc or booklet when `titles` has one, and its cover when it
    /// has none.
    static func picture(
        named name: String,
        of album: String,
        in titles: Set<String>
    ) -> String {
        let words = name.lowercased()
        let kind =
            if words.contains("booklet") || words.contains("liner") {
                " booklet"
            }
            else if words.contains("disc") || words.contains("medium") {
                " disc"
            }
            else if ["back", "tray", "spine", "inlay"]
                .contains(
                    where: words.contains
                )
            {
                " back"
            }
            else {
                ""
            }
        return titles.contains(album + kind) ? album + kind : album
    }
}
