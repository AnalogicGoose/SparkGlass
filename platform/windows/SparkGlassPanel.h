// UNCOMPILED C++/WinRT ADAPTER — mirrors the verified C# WinUI 3 architecture
// in platform/windows/SparkGlass.WinUI/ (D3D11 + CreateSwapChainForComposition +
// ISwapChainPanelNative + ANGLE eglCreateDeviceANGLE / EGL_D3D_TEXTURE_ANGLE).
// Not built with MSVC in this environment (no VS C++ toolchain installed);
// see platform/windows/README.md before wiring into a C++/WinRT project.

#pragma once

#include <EGL/egl.h>
#include <EGL/eglext.h>
#include <GLES2/gl2.h>
#include <d3d11.h>
#include <dxgi1_3.h>
#include <microsoft.ui.xaml.media.dxinterop.h>
#include <winrt/Microsoft.UI.Xaml.Controls.h>
#include <wrl/client.h>

#include "spark_glass.h"

namespace SparkGlass {

class SparkGlassPanel {
public:
    explicit SparkGlassPanel(winrt::Microsoft::UI::Xaml::Controls::SwapChainPanel const& panel);
    ~SparkGlassPanel();

    SparkGlassPanel(SparkGlassPanel const&) = delete;
    SparkGlassPanel& operator=(SparkGlassPanel const&) = delete;

    void EnsureContext(uint32_t widthPx, uint32_t heightPx, float scaleX = 1.0f, float scaleY = 1.0f);
    void Resize(uint32_t widthPx, uint32_t heightPx, float scaleX = 1.0f, float scaleY = 1.0f);
    void SetBackdropRgba8(const void* rgbaTopDown, int32_t width, int32_t height);
    void RenderFrame(SGFrame const& frame);
    void ResetContext();

private:
    bool CreateRenderTextureAndPbuffer(uint32_t widthPx, uint32_t heightPx);
    void ReleaseBackdrop();

    winrt::Microsoft::UI::Xaml::Controls::SwapChainPanel m_panel{ nullptr };

    Microsoft::WRL::ComPtr<ID3D11Device> m_d3dDevice;
    Microsoft::WRL::ComPtr<ID3D11DeviceContext> m_d3dContext;
    Microsoft::WRL::ComPtr<IDXGISwapChain1> m_swapChain;
    Microsoft::WRL::ComPtr<ID3D11Texture2D> m_renderTex;

    EGLDeviceEXT m_eglDevice = EGL_NO_DEVICE_EXT;
    EGLDisplay m_display = EGL_NO_DISPLAY;
    EGLContext m_context = EGL_NO_CONTEXT;
    EGLSurface m_surface = EGL_NO_SURFACE;
    EGLConfig m_config = nullptr;

    SparkGlassContext* m_sparkGlass = nullptr;
    SGTextureHandle m_backdropHandle = 0;
    GLuint m_backdropGlTex = 0;
    uint32_t m_widthPx = 0;
    uint32_t m_heightPx = 0;
};

} // namespace SparkGlass
