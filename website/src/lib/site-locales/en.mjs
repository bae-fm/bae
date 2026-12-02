export default {
  metaDescription:
    'bae is a music library for the albums you own, on your phone and desktop, synced through cloud storage you already have. bae is pre-1.0 and not ready for general use.',
  title: 'bae: your music everywhere',
  navDocs: 'Docs',
  navDownload: 'Download',
  languageLabel: 'Language',
  heroTitle: ['Your music,', 'everywhere'],
  heroText:
    'All your music, on all your devices, synced through your cloud storage. No server to keep running.',
  heroBold: 'Private, yours.',
  statusLabel: 'bae development status',
  statusTitle: 'Not ready for general use.',
  statusText: 'Testing builds only. Data and sync formats will change without migration.',
  downloadMac: 'Download for macOS',
  seeFeatures: 'See features',
  noteSynced: 'Synced',
  noteSyncedSub: 'across your devices',
  noteCloud: 'Your cloud',
  noteCloudSub: 'Dropbox, iCloud, OneDrive, S3',
  syncEyebrow: 'Private',
  syncTitle: ['For you and yours,', 'on every device'],
  syncText:
    'Your devices sync through your cloud storage, encrypted the whole way. Only you and the people you invite can read your library.',
  desktop: 'Your desktop',
  phone: 'Your phone',
  holdsKeys: 'holds the keys',
  cloudStorage: 'Your cloud storage',
  cloudEncrypted: 'encrypted data',
  libraryEyebrow: 'Curated',
  libraryTitle: ['Your whole collection,', 'release-accurate'],
  libraryText: 'Bring the albums you own into one library, then take them anywhere.',
  // The feature rows: how bae gets an album's data, what that gives you, where
  // you can use it and how it plays.
  rows: [
    {
      title: 'Folders to releases',
      text: 'bae matches each folder to its release. Releases of the same album are grouped together.',
    },
    {
      title: 'The bigger picture',
      text: 'Each release gets its cover, back and booklet scans, so you can read the liner notes.',
    },
    {
      title: 'Credits that connect',
      text: 'Each release gets track credits, artist photos and bios, and composers and works, linked across your library.',
    },
    {
      title: 'Whole library, every device',
      text: 'Your cloud holds the library. Every device sees it all. Tracks download as they play; pins play offline.',
    },
    {
      title: 'Authentic playback',
      text: 'bae plays each release the way it was made.',
    },
  ],
  matchScene: {
    readingTags: 'Reading tags',
    calculatingDiscId: 'Calculating Disc ID',
    extractingBarcode: 'Extracting barcode',
    readingCatalogNumber: 'Reading catalog number',
    matchingRelease: 'Matching release',
  },
  engineEyebrow: 'Native',
  engineTitle: ['Native apps on', 'every platform'],
  engineText:
    'Each app is native to its platform. They all use the same Rust core for your library, playback, sync, and encryption.',
  rustCore: 'Rust core',
  rustCoreSub: 'library · playback · sync · encryption',
  sharedRustCore: 'shared Rust core',
  deps: [
    ['FFmpeg', 'audio decoding'],
    ['SQLite', 'library database'],
    ['Cloud storage', 'sync backend'],
  ],
  playbackEyebrow: 'Faithful',
  playbackTitle: 'Built around your files',
  minis: [
    ['Original quality', 'Your files stay exactly as they are. Playback uses the original files.'],
    ['Local first', 'Match folders to releases without changing your files. Add cloud storage when you want sync.'],
    ['Plays offline', 'Pin releases to your device. They keep playing offline.'],
  ],
  endAria: 'Bring your collection home',
  endPrefix: 'Bring your collection',
  endFallback: 'home.',
  endText: 'Private, open source, and in active development. Everything you add stays yours.',
  footerStatus: 'private & open source',
  cycleWords: ['home', 'everywhere', 'together', 'offline', 'under control'],
};
