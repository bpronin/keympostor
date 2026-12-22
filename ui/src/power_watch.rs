use keympostor::hook::KeyboardHook;
use log::trace;
use std::cell::RefCell;
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::System::Power::{
    HPOWERNOTIFY, RegisterSuspendResumeNotification, UnregisterSuspendResumeNotification,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DEVICE_NOTIFY_WINDOW_HANDLE, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND, PBT_APMSUSPEND,
    WM_POWERBROADCAST,
};

#[derive(Default)]
pub(crate) struct PowerWatcher {
    power_handle: RefCell<HPOWERNOTIFY>,
}

impl PowerWatcher {
    pub(crate) fn setup(&self, owner: HWND) {
        let handle = unsafe {
            RegisterSuspendResumeNotification(HANDLE::from(owner), DEVICE_NOTIFY_WINDOW_HANDLE)
        }
        .expect("Failed to register suspend/resume notification");
        self.power_handle.replace(handle);
    }

    pub(crate) fn handle_raw_event(&self, msg: u32, w_param: usize, key_hook: &KeyboardHook) {
        if msg == WM_POWERBROADCAST {
            let event = w_param as u32;
            trace!("Power event received: {:#x}", event);

            match event {
                PBT_APMRESUMESUSPEND | PBT_APMRESUMEAUTOMATIC => {
                    key_hook.install();
                }
                PBT_APMSUSPEND => {
                    key_hook.uninstall();
                }
                _ => {}
            }
        }
    }
}

impl Drop for PowerWatcher {
    fn drop(&mut self) {
        unsafe {
            let handle = self.power_handle.take();
            if handle.is_invalid() {
                return;
            }

            UnregisterSuspendResumeNotification(handle)
        }
        .expect("Failed to unregister suspend/resume notification");
    }
}
