# IosReleaseDetails

The Details page, opened by the Details button of the album page's head, under the back bar (`IosDetailScreen`): the album's title with its artist under it, then one section under another, in this order: Release, Catalogs, Files, Musicians, Works, Production, Other. Each section is left out when it has nothing in it.

Props are as `MacReleaseDetails` takes them, with `files` as well, which the Mac sheet does not list: `release`, `catalogs`, `files`, `musicians`, `works`, `production`, `other`, `plain` and `hover`. A credit's row has the name over its role, and the tracks it covers at the row's end, left out when it covers every track. A work's parts are indented under it. A work opens its work page, a file the document viewer and a catalog link its catalog page; a name opens the artist's page or composer page when bae has one for them.

**In the code:** iOS: `IosReleaseDetails` (`bae-ios/bae/bae/Components/IosReleaseDetails.swift`).
