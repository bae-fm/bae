# Stars

Exploration: a 1–5 star rating. `number` draws the read-only form instead: the number and one filled star ("4 ★"), as an album header shows the person's own rating, and nothing when the album is not rated (decision #1219). A screen reader reads the number form as one picture, "4 of 5 stars", and skips the number. The number is in Android's detail text, and with `set="mac"` in the Mac's body text and with `set="ios"` in the iPhone's, as each app sets it.

**In the code:** macOS and iOS: BaeKit's `Stars` (`apps/BaeKit/Sources/BaeKitViews/Stars.swift`). Android: `Stars` (`ui/components/Stars.kt`).
