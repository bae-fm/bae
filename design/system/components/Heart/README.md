# Heart

A rating in a library whose rating system is Heart, read-only: one heart, filled (`on`) when the person gave three stars or more, an outline otherwise. The album header and track rows draw only the filled heart; the album's and the track's menus heart and clear. A screen reader reads the filled heart as a picture named Hearted, as it reads `Stars`, and skips the outline.

On macOS (`set="mac"`) and the iPhone (`set="ios"`) it is the SF Symbol `heart.fill` or `heart` at `size` points, in a square frame of that size, as the app draws it. On Android it is the Material symbol `favorite`, filled or its outline.

**In the code:** macOS and iOS: BaeKit's `Heart` (`apps/BaeKit/Sources/BaeKitViews/Heart.swift`). Android: `Heart` (`ui/components/Heart.kt`).
