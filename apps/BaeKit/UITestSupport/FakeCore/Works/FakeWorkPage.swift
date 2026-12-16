#if DEBUG
    import BaeKit

    /// What core answers the work page's reads for one work: the work, its
    /// parts, the releases that perform it, its recordings and the sizes of
    /// those sections.
    public struct FakeWorkPage: Sendable {
        public let work: BridgeWorkSummary
        public let parts: [BridgeWorkSummary]
        public let releases: [BridgeWorkReleaseSummary]
        public let tracks: [BridgeListedTrack]

        public var sections: BridgeWorkSections {
            BridgeWorkSections(
                childWorkCount: UInt64(parts.count),
                releaseCount: UInt64(releases.count),
                trackCount: UInt64(tracks.count)
            )
        }

        public init(
            work: BridgeWorkSummary,
            parts: [BridgeWorkSummary] = [],
            releases: [BridgeWorkReleaseSummary] = [],
            tracks: [BridgeListedTrack] = []
        ) {
            self.work = work
            self.parts = parts
            self.releases = releases
            self.tracks = tracks
        }

        /// A work with no cover, composed by `composer`.
        public static func summary(
            id: String,
            title: String,
            composer: String
        ) -> BridgeWorkSummary {
            BridgeWorkSummary(
                workId: id,
                title: title,
                composerNames: composer,
                representativeCover: nil
            )
        }
    }
#endif
