import Foundation

/// A gallery read's request: whose pictures it reads, and the picture the
/// person focused, which core shows while the gallery has it.
public struct GalleryRequest<Subject: Hashable & Sendable>: Hashable, Sendable {
    public let subject: Subject
    public let focus: BridgeCoverKey?

    public init(_ subject: Subject, focus: BridgeCoverKey? = nil) {
        self.subject = subject
        self.focus = focus
    }
}

extension KeyedDetailQuery
where Id == GalleryRequest<String>, Value == BridgeReleaseGallery {
    /// Reads a library release's gallery, grouped by source, through one live
    /// query whose release and focus change in place.
    /// `downloadsCatalogs` is whether this device downloads catalog pictures,
    /// which core shows only where they download.
    public init(
        _ subscription: ReleaseGallerySubscription,
        downloadsCatalogs: Bool
    ) {
        self.init(
            setId: {
                try subscription.setRelease(
                    releaseId: $0.subject,
                    focus: $0.focus,
                    downloadsCatalogs: downloadsCatalogs
                )
            },
            values: PulledValues(subscription) { snapshot in
                KeyedDetailDelivery(
                    id: GalleryRequest(
                        snapshot.request.releaseId,
                        focus: snapshot.request.focus
                    ),
                    value: snapshot.gallery
                )
            }
        )
    }
}
