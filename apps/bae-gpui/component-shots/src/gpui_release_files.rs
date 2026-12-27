use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeAudioDamage, BridgeFileAudition, BridgeMappingContainer,
    BridgeMappingFile, BridgeMappingFileRow, BridgeMappingRole, BridgePreviewTarget,
    BridgeSheetBound, BridgeSheetGroup, BridgeSheetLine, BridgeSheetLineChoices, BridgeSheetLines,
    RecordingBugReporter,
};
use bae_gpui_release_editing::{
    AuditionActions, GpuiReleaseFiles, ReleaseFileList, SheetCaptionActions, SheetLineSource,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_presentations::{stack, strings},
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.release-files.files", |window, cx| {
        let rows = vec![document("rip.log", 4_000), document("notes.txt", 2_000)];
        files(release(rows), window, cx)
    }),
    component("gpui.component.release-files.skipped-folder", |window, cx| {
        let mut audio = file("01 Northbound.flac", 33_000_000, BridgeMappingRole::Audio);
        audio.audition = Some(audition("01 Northbound.flac"));
        let damage = BridgeAudioDamage::Unreadable;
        let damaged =
            file("02 Margins.flac", 31_800_000, BridgeMappingRole::DamagedAudio { damage });
        let list = [
            audio,
            damaged,
            file("rip.log", 4_000, BridgeMappingRole::Document),
            file(".DS_Store", 6_000, BridgeMappingRole::Other),
        ];
        let list = ReleaseFileList::SkippedFolder {
            files: list.into(),
            open: Rc::new(|_, _, _, _| {}),
            audition: AuditionActions {
                preview: Rc::new(|_, _| {}),
                stop_preview: Rc::new(|_| {}),
            },
        };
        files(list, window, cx)
    }),
    component("gpui.component.release-files.one-file", |window, cx| {
        files(release(vec![document("rip.log", 4_000)]), window, cx)
    }),
    component("gpui.component.release-files.ignored-sheet", |window, cx| {
        let rows = vec![
            BridgeMappingFileRow::Sheet { sheet: ignored_sheet() },
            document("rip.log", 4_000),
        ];
        files(release(rows), window, cx)
    }),
    component("gpui.component.release-files.image-bae-cannot-show", |window, cx| {
        let image = file("scan.bmp", 2_400_000, BridgeMappingRole::Other);
        let rows = vec![document("rip.log", 4_000), BridgeMappingFileRow::File { file: image }];
        files(release(rows), window, cx)
    }),
];

fn files(list: ReleaseFileList, window: &mut Window, cx: &mut App) -> AnyElement {
    let files = GpuiReleaseFiles {
        list,
        stack: stack(window, cx),
        strings: strings(window, cx),
        theme: BaeShotLook::COMPONENT.theme(),
        enabled: true,
    };
    preview(div().w(px(520.)).child(files)).into_any_element()
}

fn release(rows: Vec<BridgeMappingFileRow>) -> ReleaseFileList {
    let sheets = SheetCaptionActions {
        open: Rc::new(|_, _, _, _| {}),
        place: Rc::new(|_, _, _, _| {}),
        bind: Rc::new(|_, _, _, _, _| {}),
        choices: SheetLineSource::Listed(BugReports::new(
            Arc::new(RecordingBugReporter::default()),
        )),
    };
    ReleaseFileList::Release { rows: rows.into(), sheets }
}

fn file(name: &str, size: u64, role: BridgeMappingRole) -> BridgeMappingFile {
    BridgeMappingFile { file_id: name.into(), name: name.into(), size, audition: None, role }
}

fn document(name: &str, size: u64) -> BridgeMappingFileRow {
    BridgeMappingFileRow::File { file: file(name, size, BridgeMappingRole::Document) }
}

fn audition(name: &str) -> BridgeFileAudition {
    let target = BridgePreviewTarget {
        path: name.as_bytes().to_vec(),
        name: name.into(),
        start_sample: 0,
        end_sample: None,
    };
    BridgeFileAudition { target, previewing: false }
}

/// A sheet the person set to Ignored, whose one FILE line plays from the release's image.
fn ignored_sheet() -> BridgeSheetGroup {
    let audio = BridgeMappingContainer {
        file_id: "Northbound.flac".into(),
        name: "Northbound.flac".into(),
    };
    let line = BridgeSheetLine {
        file_reference: "Northbound.wav".into(),
        bound: Some(audio.clone()),
        choices: BridgeSheetLineChoices::Listed { options: Vec::new() },
    };
    BridgeSheetGroup {
        sheet_id: "Northbound.cue".into(),
        name: "Northbound.cue".into(),
        bound: BridgeSheetBound::Describes { container: audio },
        bound_audio: BridgeSheetLines::One { line },
        unbound_references: BridgeSheetLines::None,
        assigned: None,
        side_choices: Vec::new(),
    }
}
