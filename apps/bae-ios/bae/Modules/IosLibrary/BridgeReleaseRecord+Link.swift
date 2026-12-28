import BaeKit
import BaeKitServices
import IosComponents

extension BridgeReleaseRecord {
    /// The record as a link to its catalog's page.
    var link: IosReleaseLink {
        IosReleaseLink(
            name: bridgeCatalogName(catalog: catalog),
            site: bridgeCatalogSite(catalog: catalog),
            url: url
        )
    }
}
