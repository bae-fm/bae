import Foundation

extension BridgeMembersView {
    /// How many people and devices the library has: "2 people · 3 devices".
    public var countsText: String {
        // An Int makes the keys "%lld people" and "%lld devices", as the
        // apps' string catalogs have them.
        FactList.joined([
            String(localized: "\(Int(members)) people"),
            String(localized: "\(Int(devices)) devices"),
        ])
    }
}
