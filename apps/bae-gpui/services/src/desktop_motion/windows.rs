use std::cell::Cell;

use async_channel::{Sender, TrySendError};
use gpui::{App, Global, Task};
use windows::{
    core::BOOL,
    Win32::{
        Foundation::{LPARAM, LRESULT, WPARAM},
        System::Threading::GetCurrentThreadId,
        UI::WindowsAndMessaging::{
            CallNextHookEx, SetWindowsHookExW, SystemParametersInfoW, UnhookWindowsHookEx,
            CWPSTRUCT, HC_ACTION, HHOOK, SPI_GETCLIENTAREAANIMATION,
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WH_CALLWNDPROC, WM_SETTINGCHANGE,
        },
    },
};

thread_local! {
    static SETTINGS_CHANGED: Cell<Option<Sender<()>>> = const { Cell::new(None) };
}

pub struct DesktopMotion {
    hook: HHOOK,
    _task: Task<()>,
}

impl Global for DesktopMotion {}

impl DesktopMotion {
    pub fn install(cx: &mut App) {
        if cx.has_global::<Self>() {
            return;
        }
        let (changed, changes) = async_channel::bounded(1);
        // Listen on bae's UI thread so its top-level windows receive the same
        // preference, including windows opened after the main window closes.
        let hook = unsafe {
            SetWindowsHookExW(WH_CALLWNDPROC, Some(window_message), None, GetCurrentThreadId())
        };
        refresh(cx);
        let hook = match hook {
            Ok(hook) => hook,
            Err(error) => {
                tracing::warn!(%error, "Could not listen for Windows motion preference changes");
                return;
            }
        };
        SETTINGS_CHANGED.set(Some(changed));
        let task = cx.spawn(async move |cx| {
            while changes.recv().await.is_ok() {
                cx.update(refresh);
            }
        });
        cx.set_global(Self { hook, _task: task });
    }
}

impl Drop for DesktopMotion {
    fn drop(&mut self) {
        drop(SETTINGS_CHANGED.try_with(Cell::take));
        // This service installed the hook on its app's UI thread.
        if let Err(error) = unsafe { UnhookWindowsHookEx(self.hook) } {
            tracing::warn!(%error, "Could not stop listening for Windows motion preference changes");
        }
    }
}

fn refresh(cx: &mut App) {
    let mut enabled = BOOL::default();
    // SPI_GETCLIENTAREAANIMATION writes one BOOL to the supplied pointer.
    let result = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut enabled).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    match result {
        Ok(()) => cx.set_reduce_motion(!enabled.as_bool()),
        Err(error) => tracing::warn!(%error, "Could not read the Windows motion preference"),
    }
}

unsafe extern "system" fn window_message(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // Windows supplies a valid CWPSTRUCT for the duration of an HC_ACTION callback.
    if code == HC_ACTION as i32
        && unsafe { (*(lparam.0 as *const CWPSTRUCT)).message } == WM_SETTINGCHANGE
    {
        let told = SETTINGS_CHANGED.try_with(|slot| {
            if let Some(sender) = slot.take() {
                match sender.try_send(()) {
                    // One pending notification suffices because the task reads the current setting.
                    Ok(()) | Err(TrySendError::Full(())) => {}
                    Err(TrySendError::Closed(())) => {
                        tracing::warn!("No task reads Windows motion preference changes");
                    }
                }
                slot.set(Some(sender));
            }
        });
        if let Err(error) = told {
            tracing::debug!(%error, "The thread is ending and drops a Windows motion change");
        }
    }
    // The hook observes the message and leaves it in the chain for GPUI.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}
