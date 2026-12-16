#if DEBUG
    import BaeKit

    extension BridgeLibraryBrowseSection {
        /// The fixture section whose rows include this grid position.
        public static func containing(
            _ position: UInt64,
            in sections: [Self]
        ) -> Self? {
            sections.first {
                position >= $0.firstPosition
                    && position - $0.firstPosition < $0.albumCount
            }
        }
    }
#endif
