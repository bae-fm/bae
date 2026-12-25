import Foundation

extension BridgeMember {
    /// How many devices the person has in the library: "1 device".
    public var deviceCountText: String {
        // An Int makes the key "%lld devices", as the apps' string catalogs
        // have it.
        String(
            localized: "\(Int(activeDeviceCount)) devices",
            comment: "How many devices a person has in the library"
        )
    }

    /// The person's role and how many devices they have: "Member · 1 device".
    public var roleAndDevicesText: String {
        FactList.joined([role.label, deviceCountText])
    }
}
