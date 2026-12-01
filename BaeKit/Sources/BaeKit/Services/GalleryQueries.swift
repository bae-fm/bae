import Foundation

// A candidate's picker reads import's cover gallery, which the desktop
// bindings alone carry.
#if os(macOS)
    extension KeyedDetailQuery where Id == Data, Value == BridgeCoverGallery {
        /// Reads the covers an import candidate's picker offers through one
        /// live query whose candidate changes in place.
        public init(_ subscription: CoverGallerySubscription) {
            self.init(
                setId: { try subscription.setCandidate(candidateKey: $0) },
                values: PulledValues(subscription) {
                    KeyedDetailDelivery(id: $0.candidateKey, value: $0.gallery)
                }
            )
        }
    }
#endif

extension KeyedDetailQuery
where Id == String, Value == BridgeReleaseGallery {
    /// Reads a library release's gallery, grouped by source, through one live
    /// query whose release changes in place.
    public init(_ subscription: ReleaseGallerySubscription) {
        self.init(
            setId: { try subscription.setRelease(releaseId: $0) },
            values: PulledValues(subscription) {
                KeyedDetailDelivery(id: $0.releaseId, value: $0.gallery)
            }
        )
    }
}
