# MacProgressRing

The progress ring: it fills clockwise from the top in the accent over a hairline, with round ends, as far as a transfer has got, or turns a quarter arc. The title bar's Activity button, a file's transfer in the Storage Manager's inspector, the import list's identifying button, the lightbox's wait for a picture and a saving track's row are this ring.

- `value`: how far the work has got, from 0 to 1. With no value and no `turns`, the track alone shows, as for a file with no share yet.
- `turns`: a quarter arc turns in place of a share, in eight steps with reduced motion.
- `label` names the ring for VoiceOver. Without one, what surrounds the ring names it.
- `stage` draws the ring in the dark colours, on the lightbox's stage.

**In the code:** macOS: `MacProgressRing` (`apps/bae-macos/bae/Modules/MacComponents/MacProgressRing.swift`), which hosts `ProgressRingNSView` (`apps/bae-macos/bae/Modules/MacComponents/ProgressRingNSView.swift`) with the layers of `ProgressRingLayers` (`apps/BaeKit/Sources/BaeKitStore/ProgressRingLayers.swift`).
