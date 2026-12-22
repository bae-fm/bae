@testable import MacComponents

extension LightboxImageLoad {
    /// Whether the lightbox finished reading Live Text or failed to load.
    func ended() -> Bool {
        switch phase {
        case .analysed, .failed: return true
        case .loading, .decoded: return false
        }
    }

    /// Whether the lightbox has its image and Live Text finished reading it.
    func endedWithImage() -> Bool {
        phase.image != nil && ended()
    }
}
