//! The desktop behind a window, live (feature `desktop`, Windows only).
//!
//! Glass bends what is beneath it, and a window cannot see the desktop. A
//! [`DesktopFeed`] reads one part of a screen through Windows' Desktop Duplication
//! and hands the host a new picture whenever that part looks different. The host
//! draws it as the glass's backdrop.
//!
//! The window that shows the glass has to be left out of what is read, or the glass
//! would see itself: call [`exclude_window`] first. It stays in ordinary screenshots,
//! but programs that record through Desktop Duplication do not see it.
//!
//! Pictures are only handed to the host. Nothing is read once the feed is dropped.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{E_ACCESSDENIED, HMODULE, HWND, RECT};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAP_READ,
    D3D11_MAPPED_SUBRESOURCE, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_MODE_ROTATION_IDENTITY, DXGI_MODE_ROTATION_UNSPECIFIED,
    DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_NOT_FOUND, DXGI_ERROR_UNSUPPORTED,
    DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO, IDXGIAdapter1, IDXGIFactory1, IDXGIOutput1,
    IDXGIOutput5, IDXGIOutputDuplication,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::core::{BOOL, Interface, Result, s, w};

/// A part of the desktop in physical pixels, counted as Windows counts all screens
/// together: a screen left of the main one has negative places.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DesktopRegion {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// What a [`DesktopRegion`] looks like: rows from the top, four bytes a pixel, blue
/// first, wholly opaque.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesktopPicture {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

/// What a [`DesktopFeed`] tells its host.
#[derive(Clone, Debug)]
pub enum DesktopEvent {
    /// The region looks different now.
    Picture(DesktopPicture),
    /// The desktop cannot be followed (any more), and nothing else comes: the region is
    /// not all on one unrotated screen, another reader in this program holds the screen,
    /// or Windows refuses. The host keeps its last picture or drops the glass.
    Ended,
}

/// Leaves the window (an `HWND`) out of Desktop Duplication, or puts it back. Says
/// whether Windows did; when it did not, do not start a [`DesktopFeed`] beneath it.
pub fn exclude_window(window: isize, excluded: bool) -> bool {
    /// `WCA_EXCLUDED_FROM_DDA` of `WINDOWCOMPOSITIONATTRIB`. Windows publishes no import
    /// library for the call that takes it.
    const EXCLUDED_FROM_DUPLICATION: u32 = 24;
    #[repr(C)]
    struct Attribute {
        kind: u32,
        data: *mut BOOL,
        size: usize,
    }
    type SetAttribute = unsafe extern "system" fn(HWND, *mut Attribute) -> BOOL;
    let mut value = BOOL::from(excluded);
    let mut attribute = Attribute {
        kind: EXCLUDED_FROM_DUPLICATION,
        data: &mut value,
        size: size_of::<BOOL>(),
    };
    // SAFETY: the name belongs to a function of this signature, and what it is given
    // outlives the call. Windows checks the window itself.
    unsafe {
        let Ok(user32) = GetModuleHandleW(w!("user32.dll")) else {
            return false;
        };
        let Some(set) = GetProcAddress(user32, s!("SetWindowCompositionAttribute")) else {
            return false;
        };
        let set: SetAttribute = std::mem::transmute(set);
        set(HWND(window as *mut _), &mut attribute).as_bool()
    }
}

/// Follows a part of the desktop on a thread of its own until it is dropped. The thread
/// sleeps while the screen is still.
#[derive(Debug)]
pub struct DesktopFeed {
    stop: Arc<AtomicBool>,
}

impl DesktopFeed {
    /// `tell` runs on the feed's thread. It gets the first picture soon after, and once
    /// [`DesktopEvent::Ended`] has come, nothing more.
    pub fn open(
        region: DesktopRegion,
        tell: impl FnMut(DesktopEvent) + Send + 'static,
    ) -> std::io::Result<Self> {
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        std::thread::Builder::new()
            .name("sparkglass-desktop".into())
            .spawn(move || follow(region, &stopped, tell))?;
        Ok(Self { stop })
    }
}

impl Drop for DesktopFeed {
    /// The thread ends by itself within [`LOOK`].
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// How long the thread waits for a change before it sees whether it should stop.
const LOOK: Duration = Duration::from_millis(100);
/// How long to wait after losing the screen, and how long it may stay lost. A screen that
/// changes its mode is back at once; the feed before this one lets go within [`LOOK`].
const RETRY: Duration = Duration::from_millis(50);
const GIVE_UP: Duration = Duration::from_secs(2);

fn follow(region: DesktopRegion, stop: &AtomicBool, mut tell: impl FnMut(DesktopEvent)) {
    let mut screen: Option<Screen> = None;
    let mut shown: Option<DesktopPicture> = None;
    let mut lost: Option<Instant> = None;
    while !stop.load(Ordering::Relaxed) {
        let seen = match &mut screen {
            Some(screen) => screen.look().inspect(|_| lost = None),
            None => Screen::open(region).map(|opened| {
                screen = Some(opened);
                None
            }),
        };
        match seen {
            Ok(None) => {}
            Ok(Some(picture)) => {
                if shown.as_ref() != Some(&picture) && !stop.load(Ordering::Relaxed) {
                    shown = Some(picture.clone());
                    tell(DesktopEvent::Picture(picture));
                }
            }
            Err(error) => {
                screen = None;
                let now = Instant::now();
                let since = *lost.get_or_insert(now);
                // The lock screen and a question for an administrator end when they end.
                if error.code() == E_ACCESSDENIED {
                    lost = Some(now);
                } else if error.code() == DXGI_ERROR_UNSUPPORTED || now - since >= GIVE_UP {
                    return tell(DesktopEvent::Ended);
                }
                std::thread::sleep(RETRY);
            }
        }
    }
}

/// One screen being read, and the texture its region is copied through.
struct Screen {
    context: ID3D11DeviceContext,
    duplication: IDXGIOutputDuplication,
    copy: ID3D11Texture2D,
    part: D3D11_BOX,
}

impl Screen {
    fn open(region: DesktopRegion) -> Result<Self> {
        let (adapter, output, part) = screen_of(region)?;
        // SAFETY: plain calls on objects held here, with descriptions that outlive them.
        unsafe {
            let (mut device, mut context) = (None, None);
            D3D11CreateDevice(
                &adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
            let (Some(device), Some(context)) = (device, context) else {
                return Err(DXGI_ERROR_UNSUPPORTED.into());
            };
            let duplication = duplicate(&output, &device)?;
            let rotation = duplication.GetDesc().Rotation;
            if rotation != DXGI_MODE_ROTATION_IDENTITY && rotation != DXGI_MODE_ROTATION_UNSPECIFIED
            {
                return Err(DXGI_ERROR_UNSUPPORTED.into());
            }
            let description = D3D11_TEXTURE2D_DESC {
                Width: region.width,
                Height: region.height,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_STAGING,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                ..Default::default()
            };
            let mut copy = None;
            device.CreateTexture2D(&description, None, Some(&mut copy))?;
            Ok(Self {
                context,
                duplication,
                copy: copy.ok_or(DXGI_ERROR_UNSUPPORTED)?,
                part,
            })
        }
    }

    /// Waits up to [`LOOK`] for the screen to change, and reads the region if it did.
    fn look(&mut self) -> Result<Option<DesktopPicture>> {
        let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
        let mut frame = None;
        // SAFETY: the frame is let go of before the next one is asked for.
        unsafe {
            let wait = LOOK.as_millis() as u32;
            match self
                .duplication
                .AcquireNextFrame(wait, &mut info, &mut frame)
            {
                Err(error) if error.code() == DXGI_ERROR_WAIT_TIMEOUT => return Ok(None),
                other => other?,
            }
            // Only the pointer moved, or a film that Windows blacks out is on the screen.
            let news = info.LastPresentTime != 0 && !info.ProtectedContentMaskedOut.as_bool();
            let copied = match frame.filter(|_| news) {
                Some(frame) => frame
                    .cast::<ID3D11Texture2D>()
                    .and_then(|frame| self.take(&frame)),
                None => Ok(false),
            };
            self.duplication.ReleaseFrame()?;
            if copied? {
                self.read().map(Some)
            } else {
                Ok(None)
            }
        }
    }

    /// Copies the region out of `frame`.
    unsafe fn take(&self, frame: &ID3D11Texture2D) -> Result<bool> {
        let mut size = D3D11_TEXTURE2D_DESC::default();
        // SAFETY: the box is checked against the frame, and the copy was made for the box.
        unsafe {
            frame.GetDesc(&mut size);
            if size.Format != DXGI_FORMAT_B8G8R8A8_UNORM {
                return Err(DXGI_ERROR_UNSUPPORTED.into());
            }
            if self.part.right > size.Width || self.part.bottom > size.Height {
                return Err(DXGI_ERROR_ACCESS_LOST.into());
            }
            self.context
                .CopySubresourceRegion(&self.copy, 0, 0, 0, 0, frame, 0, Some(&self.part));
        }
        Ok(true)
    }

    unsafe fn read(&self) -> Result<DesktopPicture> {
        let width = self.part.right - self.part.left;
        let height = self.part.bottom - self.part.top;
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        // SAFETY: the texture is mapped while its rows are read, and it holds `height` of
        // them, each `RowPitch` after the last.
        let bgra = unsafe {
            self.context
                .Map(&self.copy, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            let pitch = mapped.RowPitch as usize;
            let length = pitch * (height as usize - 1) + width as usize * 4;
            let rows = std::slice::from_raw_parts(mapped.pData.cast::<u8>(), length);
            let bgra = tight(rows, pitch, width as usize * 4);
            self.context.Unmap(&self.copy, 0);
            bgra
        };
        Ok(DesktopPicture {
            width,
            height,
            bgra,
        })
    }
}

/// The rows without what lies between them, and with nothing see-through.
fn tight(rows: &[u8], pitch: usize, wide: usize) -> Vec<u8> {
    let mut bgra: Vec<u8> = rows
        .chunks(pitch)
        .flat_map(|row| &row[..wide])
        .copied()
        .collect();
    bgra.chunks_exact_mut(4).for_each(|pixel| pixel[3] = 255);
    bgra
}

fn duplicate(output: &IDXGIOutput1, device: &ID3D11Device) -> Result<IDXGIOutputDuplication> {
    // SAFETY: both objects are alive.
    unsafe {
        // An HDR screen comes converted this way. Windows refuses it to a program that does
        // not scale itself for each screen, which gets the plain one.
        let converted = output
            .cast::<IDXGIOutput5>()
            .and_then(|output| output.DuplicateOutput1(device, 0, &[DXGI_FORMAT_B8G8R8A8_UNORM]));
        converted.or_else(|_| output.DuplicateOutput(device))
    }
}

/// The screen that has all of `region`, the adapter it hangs on, and the region on it.
fn screen_of(region: DesktopRegion) -> Result<(IDXGIAdapter1, IDXGIOutput1, D3D11_BOX)> {
    // SAFETY: plain calls; the lists end with an error.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
        let adapters = (0..).map_while(|index| factory.EnumAdapters1(index).ok());
        for adapter in adapters {
            let outputs = (0..).map_while(|index| adapter.EnumOutputs(index).ok());
            for output in outputs {
                if let Some(part) = part_of(region, output.GetDesc()?.DesktopCoordinates) {
                    return Ok((adapter, output.cast()?, part));
                }
            }
        }
    }
    Err(DXGI_ERROR_NOT_FOUND.into())
}

/// Where `region` is on `screen`, if it is all there.
fn part_of(region: DesktopRegion, screen: RECT) -> Option<D3D11_BOX> {
    let left = u32::try_from(region.x.checked_sub(screen.left)?).ok()?;
    let top = u32::try_from(region.y.checked_sub(screen.top)?).ok()?;
    let right = left.checked_add(region.width)?;
    let bottom = top.checked_add(region.height)?;
    let wide = u32::try_from(screen.right - screen.left).ok()?;
    let high = u32::try_from(screen.bottom - screen.top).ok()?;
    let fits = region.width > 0 && region.height > 0 && right <= wide && bottom <= high;
    fits.then_some(D3D11_BOX {
        left,
        top,
        front: 0,
        right,
        bottom,
        back: 1,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    const LEFT_SCREEN: RECT = RECT {
        left: -1920,
        top: 30,
        right: 0,
        bottom: 1110,
    };

    fn region(x: i32, y: i32, width: u32, height: u32) -> DesktopRegion {
        DesktopRegion {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn a_region_is_counted_from_its_own_screen() {
        let part = part_of(region(-300, 40, 200, 100), LEFT_SCREEN).unwrap();
        assert_eq!(
            (part.left, part.top, part.right, part.bottom),
            (1620, 10, 1820, 110)
        );
    }

    #[test]
    fn a_region_that_is_not_all_on_the_screen_has_no_part_there() {
        for outside in [
            region(-100, 40, 200, 100),
            region(-300, 20, 200, 100),
            region(-300, 1050, 200, 100),
            region(-300, 40, 0, 100),
        ] {
            assert!(part_of(outside, LEFT_SCREEN).is_none(), "{outside:?}");
        }
    }

    #[test]
    fn rows_lose_their_padding_and_nothing_is_see_through() {
        let rows = [1, 2, 3, 0, 9, 9, 9, 9, 4, 5, 6, 0];
        assert_eq!(tight(&rows, 8, 4), [1, 2, 3, 255, 4, 5, 6, 255]);
    }

    #[test]
    fn a_region_on_no_screen_ends_the_feed() {
        let (told, events) = mpsc::channel();
        let _feed = DesktopFeed::open(region(-900_000, 0, 10, 10), move |event| {
            let _ = told.send(event);
        })
        .unwrap();
        let event = events.recv_timeout(GIVE_UP * 3).unwrap();
        assert!(matches!(event, DesktopEvent::Ended));
    }

    #[test]
    fn a_window_that_does_not_exist_is_not_left_out() {
        assert!(!exclude_window(0, true));
    }

    /// Needs a real desktop: `cargo test --features desktop -- --ignored`.
    #[test]
    #[ignore = "needs a real desktop"]
    fn it_sees_the_desktop() {
        let (told, events) = mpsc::channel();
        let _feed = DesktopFeed::open(region(0, 0, 64, 48), move |event| {
            let _ = told.send(event);
        })
        .unwrap();
        match events.recv_timeout(Duration::from_secs(5)).unwrap() {
            DesktopEvent::Picture(picture) => {
                assert_eq!((picture.width, picture.height), (64, 48));
                assert_eq!(picture.bgra.len(), 64 * 48 * 4);
            }
            DesktopEvent::Ended => panic!("the desktop cannot be read here"),
        }
    }
}
