extension BridgeLackedAlbum {
    /// The artists under the title of the page of an album the library lacks:
    /// the kept release's, else the line the catalogs' lists print.
    public var artistLine: BridgeCreditLine {
        switch content {
        case .kept(let album):
            album.artistLine
        case .fetching(let credit), .unread(let credit, _, _):
            BridgeCreditLine(
                names: credit.map {
                    [BridgeCreditedName(name: $0, join: nil, link: nil)]
                } ?? []
            )
        }
    }
}
