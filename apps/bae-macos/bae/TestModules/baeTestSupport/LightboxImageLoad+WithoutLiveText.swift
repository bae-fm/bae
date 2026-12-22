@testable import MacComponents

extension LightboxImageLoad {
    /// A load whose Live Text reads no text in a picture, at once. VisionKit's
    /// reading takes a different time in each run.
    static func withoutLiveText() -> LightboxImageLoad {
        LightboxImageLoad(textReader: LiveTextReader { _ in nil })
    }
}
