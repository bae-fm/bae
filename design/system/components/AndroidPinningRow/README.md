# AndroidPinningRow

One entry of the Pinning screen: the release's name with Cancel (×) on its line (a release since removed from the library reads “Release no longer in library” in secondary text, so it isn't taken for a title), files and size, then Queued to pin, the shared bar (`AndroidProgress`) with bytes, or Could not pin, a quiet danger notice with Details (the error in a dialog) and Retry.

**In the code:** Android: `AndroidPinningRow` (`ui/storage/AndroidPinningRow.kt`).

`waiting`: Waiting to pin with Retry, for a pin whose file is missing or changed on the computer that keeps the library; `reason` names the file.
