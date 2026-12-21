# SparkGlass on Windows — WinUI 3 + D3D11 + ANGLE

**Status: C# WinUI 3 integration (`SparkGlass.WinUI` + `SparkGlass.WinUI.Compare`) is built and verified on real Windows** (D3D11 `CreateSwapChainForComposition` + `ISwapChainPanelNative` + ANGLE `av_libglesv2.dll` + `spark_glass.dll` C ABI, verified by pixel RMSE comparison and live OS `PrintWindow` screenshots in both Side-by-Side Compare and WinUI 3 Native Overlay modes). The C++/WinRT adapter (`SparkGlassPanel.h`/`.cpp`) is updated to match the verified D3D11 + ANGLE architecture, but remains **MSVC-compile-pending** (no Visual Studio C++ toolchain installed in this environment).

## Architecture

```text
WinUI 3 App (.NET 9, Windows App SDK 1.8, unpackaged or MSIX)
  └─ SparkGlassPanel (Grid: SwapChainPanel + XAML OverlayContent)
       └─ SparkGlassHost
            ├─ ID3D11Device + ID3D11DeviceContext (D3D11_CREATE_DEVICE_BGRA_SUPPORT)
            ├─ IDXGISwapChain1/2 (CreateSwapChainForComposition, BGRA8_UNORM, FLIP_SEQUENTIAL, PREMULTIPLIED)
            │    ├─ ISwapChainPanelNative::SetSwapChain (WinUI 3 GUID 63aad0b8-7c24-40ff-85a8-640d944cc325)
            │    └─ IDXGISwapChain2::SetMatrixTransform (1/scaleX, 1/scaleY for DPI)
            ├─ Offscreen ID3D11Texture2D renderTex (BGRA8_UNORM)
            ├─ ANGLE (Avalonia.Angle.Windows.Natives / av_libglesv2.dll)
            │    ├─ eglCreateDeviceANGLE(EGL_D3D11_DEVICE_ANGLE, d3d11Device)
            │    ├─ eglGetPlatformDisplayEXT(EGL_PLATFORM_DEVICE_EXT, eglDevice)
            │    ├─ eglCreatePbufferFromClientBuffer(EGL_D3D_TEXTURE_ANGLE, renderTex)
            │    └─ Host intermediate GLES FBO + V-flipped blit into FBO 0 (see Y-flip note below)
            ├─ SparkGlass C ABI (spark_glass.dll)
            │    ├─ sg_create / sg_resize / sg_destroy / sg_last_create_error
            │    ├─ sg_import_gl_texture / sg_set_backdrop / sg_release_texture
            │    ├─ sg_render_frame / sg_present
            │    └─ sg_preset_element / sg_style_element / sg_menu_style
            └─ ID3D11DeviceContext::CopyResource(swapChainBackBuffer, renderTex) + Present(1, 0)
```

### Important D3D11 / ANGLE Notes Verified on Windows

- **Host-side Y-flip blit:** ANGLE's `EGL_D3D_TEXTURE_ANGLE` pbuffer maps GL `y = 0` to D3D11 `row 0` (top of the texture). Rendering `sg_present()` into a host-owned intermediate GLES FBO and blitting with inverted V (`0.5 - pos.y * 0.5`) into default FBO `0` makes `SwapChainPanel` output 100% upright on screen without modifying any SparkGlass shader.
- **`Avalonia.Angle.Windows.Natives` exports:** `av_libglesv2.dll` exports EGL symbols with an `EGL_` prefix (e.g., `EGL_Initialize`, `EGL_CreateDeviceANGLE`, `EGL_GetProcAddress`) and GLES symbols as `gl*`. `AngleEgl.cs` handles both standard `egl*` and `EGL_*` names automatically.
- **Zero-copy D3D11 backdrops:** `SparkGlassHost.ImportD3D11Backdrop` wraps an external `ID3D11Texture2D` via `EGL_D3D_TEXTURE_ANGLE` + `eglBindTexImage` without CPU readback; `UploadRgba8Backdrop` also supports CPU RGBA8 uploads for static artwork.

## Build & Run

1. **Build `spark_glass.dll` and the pure SparkGlass reference `sandbox.exe`:**
   ```powershell
   cargo build -p spark_glass --release --lib --features ffi
   cargo build -p spark_glass --example sandbox --features test-features --release
   ```
2. **Build the WinUI 3 solution (`SparkGlass.WinUI.sln`):**
   ```powershell
   dotnet build platform\windows\SparkGlass.WinUI.sln -c Release -p:Platform=x64
   ```
3. **Run the Side-by-Side Comparison & Native Overlay Showcase app:**
   ```powershell
   .\platform\windows\SparkGlass.WinUI.Compare\bin\x64\Release\net9.0-windows10.0.19041.0\win-x64\SparkGlass.WinUI.Compare.exe
   ```
   - Launch directly into native XAML overlay mode with `--mode overlay`.
   - Run automated headless pixel-RMSE verification (`pure_wgl` vs `winui_angle`) with:
     ```powershell
     .\SparkGlass.WinUI.Compare.exe --verify-capture <output-dir>
     ```

## Files

- `SparkGlass.WinUI.sln` — Visual Studio / .NET 9 solution for the WinUI 3 library and comparison app.
- `SparkGlass.WinUI/` — Reusable WinUI 3 C# library (`SparkGlassPanel`, `SparkGlassHost`, `GlassElement`, `GlassMenuStyle`, D3D11/ANGLE/SparkGlass interop).
- `SparkGlass.WinUI.Compare/` — Standalone unpackaged WinUI 3 app comparing Pure SparkGlass (native WGL) side-by-side against WinUI 3 + ANGLE (`SwapChainPanel`), plus an interactive WinUI 3 native XAML overlay showcase.
- `SparkGlassPanel.h` / `SparkGlassPanel.cpp` — Updated C++/WinRT adapter matching the D3D11 + ANGLE architecture (uncompiled — requires MSVC + Windows App SDK C++ headers).
