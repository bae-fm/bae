import Foundation

private final class BaeKitBundleFinder {}

extension Foundation.Bundle {
    /// The bundle of BaeKit's resources, which BaeKit's modules read their
    /// strings and images from: in the app's Contents/Resources, or beside
    /// the bundle that holds this code.
    public static let baeKit: Bundle = {
        let name = "BaeKit_BaeKit.bundle"
        let candidates = [
            Bundle.main.resourceURL,
            Bundle(for: BaeKitBundleFinder.self).resourceURL,
            Bundle.main.bundleURL,
        ]
        for candidate in candidates {
            if let url = candidate?.appendingPathComponent(name),
                let bundle = Bundle(url: url)
            {
                return bundle
            }
        }
        fatalError("BaeKit's resource bundle \(name) is missing")
    }()
}
