import Foundation

extension BridgeMemberRole {
    public var label: String {
        switch self {
        case .admin: String(localized: "Admin")
        case .member: String(localized: "Member")
        }
    }

    /// The button that changes another person's role to this one.
    public var changeLabel: String {
        switch self {
        case .admin:
            String(
                localized: "Make admin",
                table: "Membership",
                bundle: .baeKit
            )
        case .member:
            String(
                localized: "Make member",
                table: "Membership",
                bundle: .baeKit
            )
        }
    }
}
