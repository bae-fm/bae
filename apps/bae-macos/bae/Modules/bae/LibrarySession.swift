import BaeKitServices
import Observation

/// The library the app has open, from when its open lands until its session
/// ends.
@MainActor
@Observable
final class LibrarySession {
    let service: AppService
    /// Whether the library's close has started.
    private(set) var isClosing = false

    init(service: AppService) {
        self.service = service
    }

    func startClosing() {
        isClosing = true
    }
}
