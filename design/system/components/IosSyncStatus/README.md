# IosSyncStatus

How the library syncs, in the Sync settings, as MacSyncStatus on iOS: the Status row in its tone; what caused it (`cause`) and, while a wait counts down, the countdown (`countdown`) under the status in the same row; a row in the accent that fixes it (`fix`); then when this device last synced (`lastSynced`).

**In the code:** iOS: `IosSyncStatus` (`apps/bae-ios/bae/Modules/IosComponents/IosSyncStatus.swift`), which `IosSyncStatusContainer` fills from the library's sync status.
