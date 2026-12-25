# MacQRScanner

The camera's picture in the Scan a code sheet, where this Mac reads a code another device shows: 300pt tall, with a card's corners, inside a `MacSheet` titled "Scan a code". Until the picture shows, a line in secondary text on the well says why. When the camera cannot show a picture, the sheet's footer offers Enter code beside Cancel.

| `state` | What the area shows |
|---|---|
| `starting` | "Starting camera…" while the camera opens. The default. |
| `denied` | "Camera access is off. Turn it on in System Settings." |
| `unavailable` | "No camera available." |
| `camera` | The camera's picture, which bae reads the code from. |

**In the code:** macOS: `MacQRScanner` (`apps/bae-macos/bae/Modules/SettingsWindow/MacQRScanner.swift`), framed by `MacWelcomeAddCodeScanning` there.
