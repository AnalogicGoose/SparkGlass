// UNCOMPILED C++/WinRT ADAPTER — mirrors the verified C# WinUI 3 architecture
// in platform/windows/SparkGlass.WinUI/. Requires Windows App SDK + ANGLE
// headers/libraries (e.g. Avalonia.Angle.Windows.Natives or vcpkg angle) and
// MSVC C++/WinRT to compile.

#include "SparkGlassPanel.h"

#include <algorithm>
#include <cstring>
#include <vector>

#ifndef EGL_PLATFORM_DEVICE_EXT
#define EGL_PLATFORM_DEVICE_EXT 0x313F
#endif
#ifndef EGL_D3D11_DEVICE_ANGLE
#define EGL_D3D11_DEVICE_ANGLE 0x33A1
#endif
#ifndef EGL_D3D_TEXTURE_ANGLE
#define EGL_D3D_TEXTURE_ANGLE 0x33A3
#endif

using namespace winrt;
using namespace Microsoft::UI::Xaml::Controls;
using Microsoft::WRL::ComPtr;

namespace SparkGlass {

namespace {

const void* ResolveGlProc(char const* name) {
    return reinterpret_cast<const void*>(eglGetProcAddress(name));
}

} // namespace

SparkGlassPanel::SparkGlassPanel(SwapChainPanel const& panel) : m_panel(panel) {}

SparkGlassPanel::~SparkGlassPanel() {
    ResetContext();
}

void SparkGlassPanel::EnsureContext(uint32_t widthPx, uint32_t heightPx, float scaleX, float scaleY) {
    if (m_sparkGlass != nullptr) {
        Resize(widthPx, heightPx, scaleX, scaleY);
        return;
    }

    m_widthPx = std::max(1u, widthPx);
    m_heightPx = std::max(1u, heightPx);

    D3D_FEATURE_LEVEL featureLevel{};
    if (FAILED(D3D11CreateDevice(
            nullptr,
            D3D_DRIVER_TYPE_HARDWARE,
            nullptr,
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            nullptr,
            0,
            D3D11_SDK_VERSION,
            &m_d3dDevice,
            &featureLevel,
            &m_d3dContext))) {
        return;
    }

    ComPtr<IDXGIDevice> dxgiDevice;
    ComPtr<IDXGIAdapter> adapter;
    ComPtr<IDXGIFactory2> factory;
    if (FAILED(m_d3dDevice.As(&dxgiDevice)) ||
        FAILED(dxgiDevice->GetAdapter(&adapter)) ||
        FAILED(adapter->GetParent(IID_PPV_ARGS(&factory)))) {
        ResetContext();
        return;
    }

    DXGI_SWAP_CHAIN_DESC1 scDesc{};
    scDesc.Width = m_widthPx;
    scDesc.Height = m_heightPx;
    scDesc.Format = DXGI_FORMAT_B8G8R8A8_UNORM;
    scDesc.SampleDesc.Count = 1;
    scDesc.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
    scDesc.BufferCount = 2;
    scDesc.Scaling = DXGI_SCALING_STRETCH;
    scDesc.SwapEffect = DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL;
    scDesc.AlphaMode = DXGI_ALPHA_MODE_PREMULTIPLIED;

    if (FAILED(factory->CreateSwapChainForComposition(m_d3dDevice.Get(), &scDesc, nullptr, &m_swapChain))) {
        ResetContext();
        return;
    }

    ComPtr<IDXGISwapChain2> swapChain2;
    if (SUCCEEDED(m_swapChain.As(&swapChain2))) {
        DXGI_MATRIX_3X2_F matrix{};
        matrix._11 = 1.0f / std::max(1.0f, scaleX);
        matrix._22 = 1.0f / std::max(1.0f, scaleY);
        swapChain2->SetMatrixTransform(&matrix);
    }

    ComPtr<ISwapChainPanelNative> panelNative;
    winrt::com_ptr<::IUnknown> panelUnknown = m_panel.as<::IUnknown>();
    if (FAILED(panelUnknown->QueryInterface(IID_PPV_ARGS(&panelNative))) ||
        FAILED(panelNative->SetSwapChain(m_swapChain.Get()))) {
        ResetContext();
        return;
    }

    auto createDeviceAngle = reinterpret_cast<PFNEGLCREATEDEVICEANGLEPROC>(
        eglGetProcAddress("eglCreateDeviceANGLE"));
    auto getPlatformDisplayExt = reinterpret_cast<PFNEGLGETPLATFORMDISPLAYEXTPROC>(
        eglGetProcAddress("eglGetPlatformDisplayEXT"));
    if (!createDeviceAngle || !getPlatformDisplayExt) {
        ResetContext();
        return;
    }

    m_eglDevice = createDeviceAngle(EGL_D3D11_DEVICE_ANGLE, m_d3dDevice.Get(), nullptr);
    if (m_eglDevice == EGL_NO_DEVICE_EXT) {
        ResetContext();
        return;
    }

    m_display = getPlatformDisplayExt(EGL_PLATFORM_DEVICE_EXT, m_eglDevice, nullptr);
    EGLint major = 0, minor = 0;
    if (m_display == EGL_NO_DISPLAY || !eglInitialize(m_display, &major, &minor)) {
        ResetContext();
        return;
    }

    EGLint configAttribs[] = {
        EGL_SURFACE_TYPE, EGL_PBUFFER_BIT,
        EGL_RENDERABLE_TYPE, EGL_OPENGL_ES3_BIT,
        EGL_RED_SIZE, 8,
        EGL_GREEN_SIZE, 8,
        EGL_BLUE_SIZE, 8,
        EGL_ALPHA_SIZE, 8,
        EGL_NONE,
    };
    EGLint numConfigs = 0;
    if (!eglChooseConfig(m_display, configAttribs, &m_config, 1, &numConfigs) || numConfigs < 1) {
        ResetContext();
        return;
    }

    eglBindAPI(EGL_OPENGL_ES_API);
    EGLint contextAttribs[] = { EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE };
    m_context = eglCreateContext(m_display, m_config, EGL_NO_CONTEXT, contextAttribs);
    if (m_context == EGL_NO_CONTEXT) {
        ResetContext();
        return;
    }

    if (!CreateRenderTextureAndPbuffer(m_widthPx, m_heightPx) ||
        !eglMakeCurrent(m_display, m_surface, m_surface, m_context)) {
        ResetContext();
        return;
    }

    m_sparkGlass = sg_create(
        ResolveGlProc,
        static_cast<float>(m_widthPx),
        static_cast<float>(m_heightPx));
    if (!m_sparkGlass) {
        ResetContext();
    }
}

bool SparkGlassPanel::CreateRenderTextureAndPbuffer(uint32_t widthPx, uint32_t heightPx) {
    D3D11_TEXTURE2D_DESC texDesc{};
    texDesc.Width = widthPx;
    texDesc.Height = heightPx;
    texDesc.MipLevels = 1;
    texDesc.ArraySize = 1;
    texDesc.Format = DXGI_FORMAT_B8G8R8A8_UNORM;
    texDesc.SampleDesc.Count = 1;
    texDesc.Usage = D3D11_USAGE_DEFAULT;
    texDesc.BindFlags = D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE;

    if (FAILED(m_d3dDevice->CreateTexture2D(&texDesc, nullptr, &m_renderTex))) {
        return false;
    }

    EGLint surfAttribs[] = {
        EGL_WIDTH, static_cast<EGLint>(widthPx),
        EGL_HEIGHT, static_cast<EGLint>(heightPx),
        EGL_NONE,
    };
    m_surface = eglCreatePbufferFromClientBuffer(
        m_display,
        EGL_D3D_TEXTURE_ANGLE,
        reinterpret_cast<EGLClientBuffer>(m_renderTex.Get()),
        m_config,
        surfAttribs);
    return m_surface != EGL_NO_SURFACE;
}

void SparkGlassPanel::Resize(uint32_t widthPx, uint32_t heightPx, float scaleX, float scaleY) {
    if (!m_sparkGlass) {
        return;
    }
    uint32_t newW = std::max(1u, widthPx);
    uint32_t newH = std::max(1u, heightPx);

    ComPtr<IDXGISwapChain2> swapChain2;
    if (SUCCEEDED(m_swapChain.As(&swapChain2))) {
        DXGI_MATRIX_3X2_F matrix{};
        matrix._11 = 1.0f / std::max(1.0f, scaleX);
        matrix._22 = 1.0f / std::max(1.0f, scaleY);
        swapChain2->SetMatrixTransform(&matrix);
    }

    if (newW == m_widthPx && newH == m_heightPx) {
        return;
    }

    m_widthPx = newW;
    m_heightPx = newH;

    eglMakeCurrent(m_display, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
    if (m_surface != EGL_NO_SURFACE) {
        eglDestroySurface(m_display, m_surface);
        m_surface = EGL_NO_SURFACE;
    }
    m_renderTex.Reset();
    m_swapChain->ResizeBuffers(2, m_widthPx, m_heightPx, DXGI_FORMAT_B8G8R8A8_UNORM, 0);

    if (!CreateRenderTextureAndPbuffer(m_widthPx, m_heightPx) ||
        !eglMakeCurrent(m_display, m_surface, m_surface, m_context)) {
        return;
    }

    sg_resize(m_sparkGlass, static_cast<float>(m_widthPx), static_cast<float>(m_heightPx));
    if (m_backdropHandle != 0) {
        sg_set_backdrop(m_sparkGlass, m_backdropHandle);
    }
}

void SparkGlassPanel::SetBackdropRgba8(const void* rgbaTopDown, int32_t width, int32_t height) {
    if (!m_sparkGlass || !rgbaTopDown || width <= 0 || height <= 0) {
        return;
    }
    eglMakeCurrent(m_display, m_surface, m_surface, m_context);
    ReleaseBackdrop();

    const size_t stride = static_cast<size_t>(width) * 4;
    const auto* src = static_cast<const uint8_t*>(rgbaTopDown);
    std::vector<uint8_t> flipped(stride * static_cast<size_t>(height));
    for (int32_t row = 0; row < height; ++row) {
        std::memcpy(
            flipped.data() + static_cast<size_t>(height - 1 - row) * stride,
            src + static_cast<size_t>(row) * stride,
            stride);
    }

    glGenTextures(1, &m_backdropGlTex);
    glBindTexture(GL_TEXTURE_2D, m_backdropGlTex);
    glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA, width, height, 0, GL_RGBA, GL_UNSIGNED_BYTE, flipped.data());
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
    glBindTexture(GL_TEXTURE_2D, 0);

    m_backdropHandle = sg_import_gl_texture(
        m_sparkGlass, m_backdropGlTex, static_cast<float>(width), static_cast<float>(height));
    if (m_backdropHandle != 0) {
        sg_set_backdrop(m_sparkGlass, m_backdropHandle);
    }
}

void SparkGlassPanel::RenderFrame(SGFrame const& frame) {
    if (!m_sparkGlass) {
        return;
    }
    eglMakeCurrent(m_display, m_surface, m_surface, m_context);

    sg_render_frame(m_sparkGlass, &frame);
    // Note: verified on WinUI 3 + ANGLE (EGL_D3D_TEXTURE_ANGLE): ANGLE's D3D11
    // pbuffer maps GL y=0 to D3D11 row 0 (top), so a host-side intermediate FBO
    // + V-flipped blit into FBO 0 (as implemented in SparkGlassHost.cs) is
    // required before CopyResource so SwapChainPanel output is upright on screen.
    sg_present(m_sparkGlass, static_cast<int32_t>(m_widthPx), static_cast<int32_t>(m_heightPx));
    glFlush();

    ComPtr<ID3D11Texture2D> backBuffer;
    if (SUCCEEDED(m_swapChain->GetBuffer(0, IID_PPV_ARGS(&backBuffer)))) {
        m_d3dContext->CopyResource(backBuffer.Get(), m_renderTex.Get());
        m_swapChain->Present(1, 0);
    }
}

void SparkGlassPanel::ReleaseBackdrop() {
    if (m_backdropHandle != 0 && m_sparkGlass) {
        sg_release_texture(m_sparkGlass, m_backdropHandle);
        m_backdropHandle = 0;
    }
    if (m_backdropGlTex != 0) {
        glDeleteTextures(1, &m_backdropGlTex);
        m_backdropGlTex = 0;
    }
}

void SparkGlassPanel::ResetContext() {
    if (m_display != EGL_NO_DISPLAY && m_surface != EGL_NO_SURFACE && m_context != EGL_NO_CONTEXT) {
        eglMakeCurrent(m_display, m_surface, m_surface, m_context);
    }
    ReleaseBackdrop();

    if (m_sparkGlass) {
        sg_destroy(m_sparkGlass);
        m_sparkGlass = nullptr;
    }
    if (m_display != EGL_NO_DISPLAY) {
        eglMakeCurrent(m_display, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
        if (m_context != EGL_NO_CONTEXT) {
            eglDestroyContext(m_display, m_context);
            m_context = EGL_NO_CONTEXT;
        }
        if (m_surface != EGL_NO_SURFACE) {
            eglDestroySurface(m_display, m_surface);
            m_surface = EGL_NO_SURFACE;
        }
        eglTerminate(m_display);
        m_display = EGL_NO_DISPLAY;
    }
    if (m_eglDevice != EGL_NO_DEVICE_EXT) {
        auto releaseDeviceAngle = reinterpret_cast<PFNEGLRELEASEDEVICEANGLEPROC>(
            eglGetProcAddress("eglReleaseDeviceANGLE"));
        if (releaseDeviceAngle) {
            releaseDeviceAngle(m_eglDevice);
        }
        m_eglDevice = EGL_NO_DEVICE_EXT;
    }
    if (m_panel && m_swapChain) {
        ComPtr<ISwapChainPanelNative> panelNative;
        winrt::com_ptr<::IUnknown> panelUnknown = m_panel.as<::IUnknown>();
        if (SUCCEEDED(panelUnknown->QueryInterface(IID_PPV_ARGS(&panelNative)))) {
            panelNative->SetSwapChain(nullptr);
        }
    }
    m_renderTex.Reset();
    m_swapChain.Reset();
    m_d3dContext.Reset();
    m_d3dDevice.Reset();
}

} // namespace SparkGlass
