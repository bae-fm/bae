# MacStorageCell

A cell of the Storage Manager's table in every column but Release: the release's artist or media as text, its date added in tabular figures, its files or size at the column's end in tabular figures, or its storage as a `MacStorageChip`. `MacTable` draws it.

| Prop | What it does |
| --- | --- |
| `value` | The cell's text. |
| `numeric` | The value is a number (files, size): it sits at the column's end in tabular figures. |
| `date` | The value is a date: it draws in tabular figures at the column's start. |
| `state` | The storage column's state, which `MacStorageChip` draws in place of `value`. |
| `progress` | With a state that moves (uploading, pinning, detaching), how far it has got, from 0 to 1. |
| `place` | With `on` or `onlyOn`, the computer the word names: `on` in a library that a computer keeps, `onlyOn` in each library for a release that another device alone has. |

**In the code:** macOS: `MacStorageCell` (`apps/bae-macos/bae/Modules/StorageManager/StorageCells/MacStorageCell.swift`) for every column but Release, which it hands to `MacReleaseCell`.
