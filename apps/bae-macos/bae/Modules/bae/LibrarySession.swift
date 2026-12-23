import BaeKitServices

/// The library the app has open, from when its open lands until its session
/// ends.
enum LibrarySession {
    case open(AppService)
    /// The library's close has started.
    case closing(AppService)

    var service: AppService {
        switch self {
        case .open(let service), .closing(let service): service
        }
    }
}
