# IosQRScanner

The camera screen that scans a restore code or an invite, a whole screen of its own: the camera's picture fills it, drawn black, and at its foot the `instructions` on a scrim, when given, over Cancel.

**In the code:** iOS: `IosQRScanner` (`apps/bae-ios/bae/Modules/IosComponents/IosQRScanner.swift`), which reads QR codes with AVFoundation's metadata output and draws nothing over the black where the device has no camera, as the simulator has none.
