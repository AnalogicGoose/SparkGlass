//! Direct3D 11 renderer (feature `d3d11`, Windows only): draws the frames of a bar
//! swallowing its drops and opening into a panel with a button on it, and saves
//! them as one picture. There is no window; a host would draw into its swap
//! chain or composition surface instead.
//!
//! cargo run --example d3d11_glass --features d3d11 -- [out.png] [backdrop.jpg]

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    frames::save()
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The d3d11 renderer draws with Direct3D 11: run this on Windows.");
}

#[cfg(windows)]
mod frames {
    use image::{Rgba, RgbaImage, imageops};
    use spark_glass::d3d11::windows;
    use spark_glass::glam::vec2;
    use spark_glass::{D3d11Glass, GlassTone, MorphShape, shadow_border};
    use windows::Win32::Foundation::{HMODULE, POINT};
    use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
    use windows::Win32::Graphics::Direct3D11::*;
    use windows::Win32::Graphics::Dxgi::Common::*;

    const SCALE: f32 = 1.5;
    /// The canvas in pixels: the glass and the margin its shadow needs.
    const W: u32 = 1140;
    const H: u32 = 420;

    pub fn save() -> Result<(), Box<dyn std::error::Error>> {
        let mut args = std::env::args().skip(1);
        let out = args.next().unwrap_or("d3d11_glass.png".into());
        let photo = args.next().unwrap_or("assets/image1.jpg".into());

        let mut device = None;
        unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                None,
            )?;
        }
        let device = device.ok_or("no Direct3D 11 device")?;
        let context = unsafe { device.GetImmediateContext()? };

        // The backdrop reaches past the canvas, so the glass never bends in
        // something that is not there.
        let b = shadow_border(SCALE);
        let (iw, ih) = (W + 2 * b, H + 2 * b);
        let photo = image::open(photo)?.to_rgba8();
        let photo = imageops::resize(
            &photo,
            iw,
            iw * photo.height() / photo.width(),
            imageops::FilterType::Triangle,
        );
        let top = photo.height().saturating_sub(ih) / 2;
        let backdrop = RgbaImage::from_fn(iw, ih, |x, y| {
            *photo.get_pixel(x, (y + top).min(photo.height() - 1))
        });

        let target = texture(&device, D3D11_USAGE_DEFAULT)?;
        let staging = texture(&device, D3D11_USAGE_STAGING)?;
        let mut sheet = RgbaImage::new(W * 2, H * 4);
        for (column, dark) in [false, true].into_iter().enumerate() {
            let mut glass = D3d11Glass::new(&device, GlassTone { dark, tint: 0.5 })?;
            glass.prepare(W, H, SCALE, [0.0, 0.0, iw as f32, ih as f32])?;
            // A real host copies the desktop here on the GPU, then calls `blur`.
            let bgra: Vec<u8> = backdrop
                .pixels()
                .flat_map(|&Rgba([r, g, b, a])| [b, g, r, a])
                .collect();
            let to = glass.backdrop().ok_or("not prepared")?;
            unsafe { context.UpdateSubresource(to, 0, None, bgra.as_ptr() as _, iw * 4, 0) };
            glass.blur();

            for row in 0..4 {
                let shape = shape(row);
                glass.draw(&shape, &target, POINT::default())?;
                let mut picture = imageops::crop_imm(&backdrop, b, b, W, H).to_image();
                over(&mut picture, &read(&context, &target, &staging)?);
                if row == 3 {
                    // The host would draw the panel's own content in the closure,
                    // so that the button bends and blurs it too.
                    let button = MorphShape::pill(vec2(840.0, 270.0), vec2(200.0, 60.0), SCALE);
                    glass.stack(&shape, |_under, _border| Ok(()))?;
                    let canvas = [W as f32, H as f32];
                    glass.draw_stacked(&button, &target, POINT::default(), [0.0; 2], canvas)?;
                    over(&mut picture, &read(&context, &target, &staging)?);
                }
                let (x, y) = (column as u32 * W, row * H);
                imageops::replace(&mut sheet, &picture, x.into(), y.into());
            }
        }
        sheet.save(&out)?;
        println!("saved {out}");
        Ok(())
    }

    /// One moment of the motion. A host moves these numbers with its own springs.
    fn shape(moment: u32) -> MorphShape {
        const BAR: f32 = 75.0;
        let left = 60.0;
        let (width, height) =
            [(645.0, BAR), (690.0, BAR), (1010.0, 130.0), (1010.0, 300.0)][moment as usize];
        let size = vec2(width, height);
        let center = vec2(left + width / 2.0, 60.0 + height / 2.0);
        let bar = MorphShape::growing(center, size, BAR, 33.0, SCALE);
        if moment > 1 {
            return bar;
        }
        // Apart; then drawn in, the nearest first.
        let gaps = [[15.0, 105.0, 195.0, 285.0], [-45.0, 32.0, 114.0, 205.0]][moment as usize];
        (0..4).fold(bar, |shape, i| {
            let at = vec2(left + width + gaps[i] + BAR / 2.0, 60.0 + BAR / 2.0);
            // Less and less as the drop goes under, or it would swell the bar.
            let showing = ((gaps[i] + BAR) / BAR).clamp(0.0, 1.0);
            let melt = 60.0 * showing * showing * (3.0 - 2.0 * showing);
            shape.with_drop(i, at, BAR / 2.0, if moment == 0 { 0.0 } else { melt })
        })
    }

    fn texture(
        device: &ID3D11Device,
        usage: D3D11_USAGE,
    ) -> windows::core::Result<ID3D11Texture2D> {
        let staging = usage == D3D11_USAGE_STAGING;
        let desc = D3D11_TEXTURE2D_DESC {
            Width: W,
            Height: H,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: usage,
            BindFlags: if staging {
                0
            } else {
                D3D11_BIND_RENDER_TARGET.0 as u32
            },
            CPUAccessFlags: if staging {
                D3D11_CPU_ACCESS_READ.0 as u32
            } else {
                0
            },
            ..Default::default()
        };
        let mut texture = None;
        unsafe { device.CreateTexture2D(&desc, None, Some(&mut texture))? };
        texture.ok_or_else(windows::core::Error::empty)
    }

    /// The target's pixels, still premultiplied.
    fn read(
        context: &ID3D11DeviceContext,
        target: &ID3D11Texture2D,
        staging: &ID3D11Texture2D,
    ) -> windows::core::Result<RgbaImage> {
        unsafe {
            context.CopyResource(staging, target);
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            context.Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
            let picture = RgbaImage::from_fn(W, H, |x, y| {
                let at = y as usize * map.RowPitch as usize + x as usize * 4;
                let [b, g, r, a] = *((map.pData as *const u8).add(at) as *const [u8; 4]);
                Rgba([r, g, b, a])
            });
            context.Unmap(staging, 0);
            Ok(picture)
        }
    }

    /// Lays premultiplied `glass` over `picture`, as the compositor would.
    fn over(picture: &mut RgbaImage, glass: &RgbaImage) {
        for (under, over) in picture.pixels_mut().zip(glass.pixels()) {
            for i in 0..3 {
                let shown = under[i] as u32 * (255 - over[3] as u32) / 255;
                under[i] = (over[i] as u32 + shown).min(255) as u8;
            }
        }
    }
}
