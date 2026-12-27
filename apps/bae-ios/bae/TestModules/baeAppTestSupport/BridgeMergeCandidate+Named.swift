import BaeKit

extension BridgeMergeCandidate {
    /// A person the merge finder finds under `name`.
    static func named(_ name: String) -> BridgeMergeCandidate {
        BridgeMergeCandidate(
            found: BridgeArtistSearchResult(
                artist: BridgeExistingPerson(
                    personId: name,
                    name: name,
                    sortName: nil,
                    musicbrainzArtistId: nil,
                    discogsArtistId: nil
                ),
                image: nil,
                matchedOtherName: nil,
                says: nil
            ),
            sections: [.members]
        )
    }
}
