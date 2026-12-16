import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation

extension KeyedDetailQuery
where Id == GalleryRequest<Data>, Value == BridgeCoverGallery {
    /// Reads the covers an import candidate's picker offers through one live
    /// query whose candidate and focus change in place.
    init(_ subscription: CoverGallerySubscription, unanswered: UnansweredCount?)
    {
        self.init(
            setId: {
                try subscription.setCandidate(
                    candidateKey: $0.subject,
                    focus: $0.focus
                )
            },
            values: PulledValues(subscription, unanswered: unanswered) {
                snapshot in
                KeyedDetailDelivery(
                    id: GalleryRequest(
                        snapshot.request.candidateKey,
                        focus: snapshot.request.focus
                    ),
                    value: snapshot.gallery
                )
            }
        )
    }
}
