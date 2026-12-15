# MacItem

The row piece every macOS row with a leading icon is built from: `lead` (an icon, a status glyph, a progress mark), the content, then `trail` (a size, a time, a cancel mark), in secondary text so it reads after the content. The leading column is `size-lead` wide and as tall as the first line, the icon centred in it; the content starts `space-related` after it. The column stays when `lead` is empty, so a row with no icon keeps the same text edge as its neighbours. It has no inset of its own: the row it sits in places it.

`startLead` puts the icon at the column's left edge instead of its centre, so a list of links (`MacSiteLinks`) has each mark's left edge on the column's left edge.

`MacFileRow`, `MacFailedTransferRow`, the Activity panel's rows and `MacNotice`'s glyph are all built on it, so wherever they sit together, their words share one edge.

**In the code:** macOS: BaeKit's `MacItem` (`apps/BaeKit/Sources/BaeKitViews/MacItem.swift`).
