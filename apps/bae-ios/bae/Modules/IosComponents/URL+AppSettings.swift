import Foundation
import UIKit

extension URL {
    /// bae's page in the Settings app. UIKit documents its string as a URL.
    @MainActor
    public static let appSettings: URL = {
        guard let url = URL(string: UIApplication.openSettingsURLString) else {
            preconditionFailure("UIApplication.openSettingsURLString is not a URL")
        }
        return url
    }()
}
