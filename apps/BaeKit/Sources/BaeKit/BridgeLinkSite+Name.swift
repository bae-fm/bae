import Foundation

extension BridgeLinkSite {
    /// The site's name on a link, never its web address.
    public var name: String {
        bridgeLinkSiteName(site: self)
            ?? String(localized: "Website", table: "Person", bundle: .baeKit)
    }
}
