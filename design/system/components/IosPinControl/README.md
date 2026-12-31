# IosPinControl

The album page's pin control for one release while a pin is under way or has failed, under the header. `state`: queued, Queued to pin with Cancel; downloading, the bar over Pinning and its bytes (`bytes`, `progress`) with Cancel pinning; failed, the quiet notice Could not pin with Details and Retry, over Cancel. Pin and Unpin are items of the bar's More menu.

**In the code:** iOS: `IosPinControl` (`apps/bae-ios/bae/Modules/IosComponents/IosPinControl.swift`).

In a library that a computer keeps, a pin can wait for a file that is missing or changed there (`waiting`): Waiting to pin, a quiet warning notice that names the file (`reason`) with Retry, over Cancel pinning. bae tries it again by itself.
