use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutomationTool {
    ConfigGet,
    WatchedFoldersList,
    WatchedFolderAdd,
    WatchedFolderRemove,
    WatchedFoldersScan,
    ImportCandidatesList,
    ImportCandidateGet,
    ImportCandidateSkipSet,
    ImportSearch,
    ImportCandidateReleaseSelect,
    ImportCandidateFileTagsRead,
    ImportCandidateEditFieldSet,
    ImportCandidateLabelChange,
    ImportCandidateBarcodeChange,
    ImportCandidateAlbumSet,
    ImportCandidatePressingFactSet,
    ImportCandidateCoverSet,
    ImportStart,
    ReleaseDetailGet,
    ReleaseExport,
    ReleaseStorageAction,
    OutputStatus,
    ReleaseReidentify,
    ReleaseAlbumSet,
    ReleaseMetadataUpdate,
    ReleasePressingFactSet,
    LibrarySearch,
}

impl AutomationTool {
    const DESCRIPTORS: [AutomationToolDescriptor; 27] = [
        AutomationToolDescriptor {
            tool: AutomationTool::ConfigGet,
            name: "config_get",
            description: "Get active library automation config",
            schema: None,
        },
        AutomationToolDescriptor {
            tool: AutomationTool::WatchedFoldersList,
            name: "watched_folders_list",
            description: "List watched import folders",
            schema: None,
        },
        AutomationToolDescriptor {
            tool: AutomationTool::WatchedFolderAdd,
            name: "watched_folder_add",
            description: "Add a watched import folder",
            schema: Some(schema_object::<PathInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::WatchedFolderRemove,
            name: "watched_folder_remove",
            description: "Remove a watched import folder, named by its key from the list",
            schema: Some(schema_object::<WatchedFolderKeyInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::WatchedFoldersScan,
            name: "watched_folders_scan",
            description: "Scan watched import folders",
            schema: Some(schema_object::<ScanWait>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ImportCandidatesList,
            name: "import_candidates_list",
            description: "List indexed import candidates",
            schema: None,
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ImportCandidateGet,
            name: "import_candidate_get",
            description: "Get an indexed import candidate",
            schema: Some(schema_object::<CandidateKeyInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ImportCandidateSkipSet,
            name: "import_candidate_skip_set",
            description: "Set candidate skipped state",
            schema: Some(schema_object::<CandidateSkipSetInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ImportSearch,
            name: "import_search",
            description: "Search metadata sources for import",
            schema: Some(schema_object::<AutomationSearchQuery>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ImportCandidateReleaseSelect,
            name: "import_candidate_release_select",
            description: "Link a candidate to an external release and read its metadata draft from it",
            schema: Some(schema_object::<CandidateReleaseInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ImportCandidateFileTagsRead,
            name: "import_candidate_file_tags_read",
            description: "Read a candidate's metadata draft from its files' own tags, keeping its release link",
            schema: Some(schema_object::<CandidateKeyInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ImportCandidateEditFieldSet,
            name: "import_candidate_edit_field_set",
            description: "Type one album-level metadata field over what the candidate's pick seeds",
            schema: Some(schema_object::<CandidateEditFieldInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ImportCandidateLabelChange,
            name: "import_candidate_label_change",
            description: "Add, change or remove one of a candidate's label rows, each a label name and its catalog number",
            schema: Some(schema_object::<CandidateLabelChangeInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ImportCandidateBarcodeChange,
            name: "import_candidate_barcode_change",
            description: "Add, change or remove one of a candidate's barcode rows, each one barcode as printed",
            schema: Some(schema_object::<CandidateBarcodeChangeInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ImportCandidateAlbumSet,
            name: "import_candidate_album_set",
            description: "Pick the library album a candidate joins over the one its records name, or leave it to its records",
            schema: Some(schema_object::<CandidateAlbumInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ImportCandidatePressingFactSet,
            name: "import_candidate_pressing_fact_set",
            description: "Choose one of what a candidate's pressing is, from bae's vocabulary: its area, status or packaging, one medium's count, or one Discogs detail to add or remove",
            schema: Some(schema_object::<CandidatePressingFactInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ImportCandidateCoverSet,
            name: "import_candidate_cover_set",
            description: "Choose the cover a candidate commits with",
            schema: Some(schema_object::<CandidateCoverInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ImportStart,
            name: "import_start",
            description: "Start an import of a candidate from what it stores: its pick, its metadata edits, its track rows and its cover, to where the stored import destination says. On the computer that keeps the library the files stay where they are, and that computer serves them to the other devices. While the release the candidate's run picked is read in full, or that pick's cover is fetched, the candidate imports once the pick is stored and the fetch has ended, whether the cover arrived or not",
            schema: Some(schema_object::<CandidateKeyInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ReleaseDetailGet,
            name: "release_detail_get",
            description: "Get library release detail",
            schema: Some(schema_object::<ReleaseIdInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ReleaseExport,
            name: "release_export",
            description: "Enqueue a byte-accurate export of a release's files to a directory",
            schema: Some(schema_object::<ReleaseExportInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ReleaseStorageAction,
            name: "release_storage_action",
            description: "Run a release storage transition: upload, pin, unpin, detach audio, or cancel the one in flight or a failed move to the cloud. On the computer that keeps the library, releases have no transitions. On its other devices a release has no move to this device",
            schema: Some(schema_object::<ReleaseStorageActionInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::OutputStatus,
            name: "output_status",
            description: "Get the export queue snapshot (per-release progress)",
            schema: None,
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ReleaseReidentify,
            name: "release_reidentify",
            description: "Re-identify a library release as a catalog release: apply its every value and save, records and album with it, into the library album its records name or the one given",
            schema: Some(schema_object::<ReleaseReidentifyInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ReleaseAlbumSet,
            name: "release_album_set",
            description: "Move a library release into an existing library album, which keeps its own title and artists",
            schema: Some(schema_object::<ReleaseAlbumInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ReleaseMetadataUpdate,
            name: "release_metadata_update",
            description: "Edit a library release's album fields, its pressing's year, labels and barcodes, and its tracks' titles and artists",
            schema: Some(schema_object::<ReleaseMetadataUpdateInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::ReleasePressingFactSet,
            name: "release_pressing_fact_set",
            description: "Choose one of what a library release's pressing is, from bae's vocabulary: its area, status or packaging, one medium's count, or one Discogs detail to add or remove",
            schema: Some(schema_object::<ReleasePressingFactInput>),
        },
        AutomationToolDescriptor {
            tool: AutomationTool::LibrarySearch,
            name: "library_search",
            description: "Search the library",
            schema: Some(schema_object::<LibrarySearchInput>),
        },
    ];

    pub fn all() -> impl Iterator<Item = Self> {
        Self::DESCRIPTORS.iter().map(|descriptor| descriptor.tool)
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::DESCRIPTORS
            .iter()
            .find(|descriptor| descriptor.name == name)
            .map(|descriptor| descriptor.tool)
    }

    pub fn name(&self) -> &'static str {
        self.descriptor().name
    }

    pub fn description(&self) -> &'static str {
        self.descriptor().description
    }

    pub fn input_schema(&self) -> Map<String, Value> {
        match self.descriptor().schema {
            Some(schema) => schema(),
            None => empty_input_schema(),
        }
    }

    /// A tool with no schema takes no arguments, so an MCP call that omits them
    /// entirely is well-formed rather than a missing-argument error.
    pub fn accepts_missing_arguments(&self) -> bool {
        self.descriptor().schema.is_none()
    }

    fn descriptor(&self) -> &'static AutomationToolDescriptor {
        Self::DESCRIPTORS
            .iter()
            .find(|descriptor| descriptor.tool == *self)
            .expect("automation tool descriptor")
    }
}

#[derive(Debug, Clone, Copy)]
struct AutomationToolDescriptor {
    tool: AutomationTool,
    name: &'static str,
    description: &'static str,
    /// The tool's input shape, as the function that emits its JSON schema.
    /// `None` is a tool that takes no arguments.
    schema: Option<fn() -> Map<String, Value>>,
}

#[cfg(test)]
#[path = "tool_tests.rs"]
mod tests;
