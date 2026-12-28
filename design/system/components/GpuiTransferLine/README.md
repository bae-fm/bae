# GpuiTransferLine

The Activity panel shows a transfer’s label, its count of releases or people, and a progress bar. A wait replaces the count. Pause and Resume control the queue. Pinning and moving to this computer share the download queue.

The preview keeps the Mac row name “Moving to This Mac” for comparison. The line and its progress bar say “Moving to This computer”.

See `MacTransferLine` for the component’s props and states.

**In the code:** Windows and Linux: `GpuiTransferLine` (`apps/bae-gpui/src/transfer_line.rs`), with `QueuePauseButton` (`apps/bae-gpui/storage-manager/src/queue_pause_button.rs`).
