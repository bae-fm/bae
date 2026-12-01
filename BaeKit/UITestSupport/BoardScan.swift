/// Which picture of the design system's artwork a board draws for a scan or a
/// catalog's image of an album, shared by the Mac and iPhone shot fixtures so
/// that both draw what the design system's gallery draws.
enum BoardScan {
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
