#if DEBUG
    import BaeKit

    extension BridgeLibraryBrowseSection {
        /// The section whose rows include this grid position.
        public static func containing(
            _ position: UInt64,
            in sections: [Self]
        ) -> Self? {
            sections.first {
                position >= $0.firstPosition
                    && position - $0.firstPosition < $0.albumCount
            }
        }

        /// Which of an album's `positions` is its card, as core chooses it
        /// for the fixed reads and fakes: the one in the section `sectionId`
        /// of `sections`, else the first.
        public static func card(
            among positions: [Int],
            in sectionId: String?,
            of sections: [Self]
        ) -> Int? {
            positions.first {
                containing(UInt64($0), in: sections)?.id == sectionId
            } ?? positions.first
        }
    }
#endif
