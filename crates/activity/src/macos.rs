use super::{ActivitySource, Detection};
use std::ffi::c_void;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventSourceSecondsSinceLastEventType(state: i32, event_type: u32) -> f64;
}

#[repr(C)]
struct AudioObjectPropertyAddress {
    selector: u32,
    scope: u32,
    element: u32,
}

#[link(name = "CoreAudio", kind = "framework")]
extern "C" {
    fn AudioObjectGetPropertyData(
        object: u32,
        address: *const AudioObjectPropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: *mut u32,
        data: *mut c_void,
    ) -> i32;
}

fn property(object: u32, selector: [u8; 4]) -> Option<u32> {
    let address = AudioObjectPropertyAddress {
        selector: u32::from_be_bytes(selector),
        scope: u32::from_be_bytes(*b"glob"),
        element: 0,
    };
    let mut value = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        AudioObjectGetPropertyData(
            object,
            &address,
            0,
            std::ptr::null(),
            &mut size,
            std::ptr::addr_of_mut!(value).cast(),
        )
    };
    (status == 0 && size == 4).then_some(value)
}

fn microphone() -> Option<bool> {
    let device = property(1, *b"dIn ")?;
    if device == 0 {
        return None;
    }
    Some(property(device, *b"gone")? != 0)
}

pub(super) struct Source;
impl ActivitySource for Source {
    fn idle_sec(&mut self) -> Option<u32> {
        let seconds = unsafe { CGEventSourceSecondsSinceLastEventType(0, u32::MAX) };
        (seconds.is_finite() && seconds >= 0.0).then_some(seconds as u32)
    }
    fn probe(&mut self) -> Detection {
        // Window bounds cannot reliably distinguish fullscreen Spaces, and
        // we have no verified system-wide camera usage signal on macOS.
        Detection {
            idle_sec: self.idle_sec(),
            fullscreen: None,
            microphone: microphone(),
            camera: None,
            tray: false,
        }
    }
}
