using System.Runtime.InteropServices;
using Microsoft.UI.Xaml.Controls;
using SparkGlass.WinUI.Interop;

namespace SparkGlass.WinUI;

/// <summary>
/// Owns the D3D11 device, optional WinUI 3 SwapChainPanel swapchain, ANGLE/EGL
/// context backed by an offscreen ID3D11Texture2D, and the SparkGlass C ABI
/// context. Host-owned context and presentation per SparkGlass architecture.
/// </summary>
public sealed unsafe class SparkGlassHost : IDisposable
{
    private nint _d3dDevice;
    private nint _d3dContext;
    private nint _dxgiFactory;
    private nint _swapChain;
    private nint _renderTex;
    private SwapChainPanel? _panel;

    private nint _eglDevice;
    private nint _eglDisplay;
    private nint _eglConfig;
    private nint _eglContext;
    private nint _eglSurface;

    private nint _sparkGlass;
    private ulong _backdropHandle;
    private uint _backdropGlTex;
    private nint _backdropPbuffer;

    // Host-side intermediate FBO + Y-flip blit program:
    // ANGLE's EGL_D3D_TEXTURE_ANGLE pbuffer maps GL y=0 to D3D11 top row (row 0),
    // so sg_present() into default FBO 0 appears vertically inverted when copied
    // to a DXGI swapchain. Rendering sg_present() into _hostFbo and blitting
    // with inverted V into FBO 0 makes D3D11 presentation 100% upright without
    // modifying any SparkGlass shader.
    private uint _hostFbo;
    private uint _hostFboTex;
    private uint _blitProgram;
    private uint _blitVao;
    private int _blitTexLoc = -1;

    private readonly SGGlProc _procDelegate;
    private readonly nint _procPtr;

    private int _widthPx;
    private int _heightPx;
    private float _scaleX = 1.0f;
    private float _scaleY = 1.0f;
    private bool _disposed;

    public int WidthPx => _widthPx;
    public int HeightPx => _heightPx;
    public float ScaleX => _scaleX;
    public float ScaleY => _scaleY;
    public bool IsInitialized => _sparkGlass != 0;

    public SparkGlassHost()
    {
        _procDelegate = AngleEgl.ResolveGlProc;
        _procPtr = Marshal.GetFunctionPointerForDelegate(_procDelegate);
    }

    public void Initialize(SwapChainPanel? panel, int widthPx, int heightPx, float scaleX = 1.0f, float scaleY = 1.0f)
    {
        ObjectDisposedException.ThrowIf(_disposed, this);
        if (IsInitialized)
        {
            return;
        }

        _panel = panel;
        _widthPx = Math.Max(1, widthPx);
        _heightPx = Math.Max(1, heightPx);
        _scaleX = Math.Max(1.0f, scaleX);
        _scaleY = Math.Max(1.0f, scaleY);

        try
        {
            CreateD3DAndSwapChain();
            CreateAngleContextAndSurface();

            _sparkGlass = SparkGlassNative.sg_create(_procPtr, _widthPx, _heightPx);
            if (_sparkGlass == 0)
            {
                string? detail = SparkGlassNative.GetLastCreateError();
                throw new InvalidOperationException($"sg_create failed: {detail ?? "unknown error"}");
            }

            CreateHostBlitResources();
            CreateOrResizeHostFbo();
        }
        catch
        {
            DisposeResources();
            throw;
        }
    }

    private void CreateD3DAndSwapChain()
    {
        nint device = 0;
        nint context = 0;
        int featureLevel = 0;
        int hr = Direct3D11Interop.D3D11CreateDevice(
            0,
            Direct3D11Interop.D3D_DRIVER_TYPE_HARDWARE,
            0,
            Direct3D11Interop.D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            null,
            0,
            Direct3D11Interop.D3D11_SDK_VERSION,
            &device,
            &featureLevel,
            &context);
        Marshal.ThrowExceptionForHR(hr);
        _d3dDevice = device;
        _d3dContext = context;

        if (_panel is not null)
        {
            _dxgiFactory = Direct3D11Interop.GetDxgiFactory2(_d3dDevice);
            _swapChain = Direct3D11Interop.CreateSwapChainForComposition(
                _dxgiFactory,
                _d3dDevice,
                (uint)_widthPx,
                (uint)_heightPx);
            Direct3D11Interop.SetSwapChainScale(_swapChain, _scaleX, _scaleY);
            Direct3D11Interop.SetPanelSwapChain(_panel, _swapChain);
        }

        _renderTex = Direct3D11Interop.CreateTexture2D(
            _d3dDevice,
            (uint)_widthPx,
            (uint)_heightPx,
            Direct3D11Interop.D3D11_BIND_RENDER_TARGET | Direct3D11Interop.D3D11_BIND_SHADER_RESOURCE);
    }

    private void CreateAngleContextAndSurface()
    {
        _eglDevice = AngleEgl.eglCreateDeviceANGLE(AngleEgl.EGL_D3D11_DEVICE_ANGLE, _d3dDevice, null);
        if (_eglDevice == 0)
        {
            throw new InvalidOperationException($"eglCreateDeviceANGLE failed: 0x{AngleEgl.eglGetError():X}");
        }

        _eglDisplay = AngleEgl.eglGetPlatformDisplayEXT(AngleEgl.EGL_PLATFORM_DEVICE_EXT, _eglDevice, null);
        if (_eglDisplay == 0)
        {
            throw new InvalidOperationException($"eglGetPlatformDisplayEXT failed: 0x{AngleEgl.eglGetError():X}");
        }

        int major = 0, minor = 0;
        if (AngleEgl.eglInitialize(_eglDisplay, &major, &minor) == AngleEgl.EGL_FALSE)
        {
            throw new InvalidOperationException($"eglInitialize failed: 0x{AngleEgl.eglGetError():X}");
        }

        int* configAttribs = stackalloc int[]
        {
            AngleEgl.EGL_SURFACE_TYPE, AngleEgl.EGL_PBUFFER_BIT,
            AngleEgl.EGL_RENDERABLE_TYPE, AngleEgl.EGL_OPENGL_ES3_BIT,
            AngleEgl.EGL_RED_SIZE, 8,
            AngleEgl.EGL_GREEN_SIZE, 8,
            AngleEgl.EGL_BLUE_SIZE, 8,
            AngleEgl.EGL_ALPHA_SIZE, 8,
            AngleEgl.EGL_NONE,
        };
        nint config = 0;
        int numConfigs = 0;
        if (AngleEgl.eglChooseConfig(_eglDisplay, configAttribs, &config, 1, &numConfigs) == AngleEgl.EGL_FALSE || numConfigs < 1)
        {
            throw new InvalidOperationException($"eglChooseConfig failed: 0x{AngleEgl.eglGetError():X}");
        }
        _eglConfig = config;

        if (AngleEgl.eglBindAPI(AngleEgl.EGL_OPENGL_ES_API) == AngleEgl.EGL_FALSE)
        {
            throw new InvalidOperationException($"eglBindAPI failed: 0x{AngleEgl.eglGetError():X}");
        }

        int* ctxAttribs = stackalloc int[]
        {
            AngleEgl.EGL_CONTEXT_CLIENT_VERSION, 3,
            AngleEgl.EGL_NONE,
        };
        _eglContext = AngleEgl.eglCreateContext(_eglDisplay, _eglConfig, 0, ctxAttribs);
        if (_eglContext == 0)
        {
            throw new InvalidOperationException($"eglCreateContext (GLES 3.0) failed: 0x{AngleEgl.eglGetError():X}");
        }

        CreatePbufferSurface();
        MakeCurrent();
    }

    private void CreatePbufferSurface()
    {
        int* surfAttribs = stackalloc int[]
        {
            AngleEgl.EGL_WIDTH, _widthPx,
            AngleEgl.EGL_HEIGHT, _heightPx,
            AngleEgl.EGL_NONE,
        };
        _eglSurface = AngleEgl.eglCreatePbufferFromClientBuffer(
            _eglDisplay,
            AngleEgl.EGL_D3D_TEXTURE_ANGLE,
            _renderTex,
            _eglConfig,
            surfAttribs);
        if (_eglSurface == 0)
        {
            throw new InvalidOperationException($"eglCreatePbufferFromClientBuffer failed: 0x{AngleEgl.eglGetError():X}");
        }
    }

    private void MakeCurrent()
    {
        if (AngleEgl.eglMakeCurrent(_eglDisplay, _eglSurface, _eglSurface, _eglContext) == AngleEgl.EGL_FALSE)
        {
            throw new InvalidOperationException($"eglMakeCurrent failed: 0x{AngleEgl.eglGetError():X}");
        }
    }

    public void Resize(int widthPx, int heightPx, float scaleX, float scaleY)
    {
        ObjectDisposedException.ThrowIf(_disposed, this);
        if (!IsInitialized)
        {
            return;
        }

        int newW = Math.Max(1, widthPx);
        int newH = Math.Max(1, heightPx);
        float newSx = Math.Max(1.0f, scaleX);
        float newSy = Math.Max(1.0f, scaleY);

        if (newW == _widthPx && newH == _heightPx &&
            MathF.Abs(newSx - _scaleX) < 0.001f && MathF.Abs(newSy - _scaleY) < 0.001f)
        {
            return;
        }

        bool sizeChanged = newW != _widthPx || newH != _heightPx;
        _widthPx = newW;
        _heightPx = newH;
        _scaleX = newSx;
        _scaleY = newSy;

        if (_swapChain != 0)
        {
            if (sizeChanged)
            {
                Direct3D11Interop.ResizeSwapChainBuffers(_swapChain, (uint)_widthPx, (uint)_heightPx);
            }
            Direct3D11Interop.SetSwapChainScale(_swapChain, _scaleX, _scaleY);
        }

        if (sizeChanged)
        {
            AngleEgl.eglMakeCurrent(_eglDisplay, 0, 0, 0);
            if (_eglSurface != 0)
            {
                AngleEgl.eglDestroySurface(_eglDisplay, _eglSurface);
                _eglSurface = 0;
            }
            Direct3D11Interop.Release(ref _renderTex);

            _renderTex = Direct3D11Interop.CreateTexture2D(
                _d3dDevice,
                (uint)_widthPx,
                (uint)_heightPx,
                Direct3D11Interop.D3D11_BIND_RENDER_TARGET | Direct3D11Interop.D3D11_BIND_SHADER_RESOURCE);
            CreatePbufferSurface();
            MakeCurrent();
            CreateOrResizeHostFbo();

            SGResult res = SparkGlassNative.sg_resize(_sparkGlass, _widthPx, _heightPx);
            if (res != SGResult.Ok)
            {
                throw new InvalidOperationException($"sg_resize failed: {res} ({SparkGlassNative.GetLastError(_sparkGlass)})");
            }

            if (_backdropHandle != 0)
            {
                MakeCurrent();
                SGResult bdRes = SparkGlassNative.sg_set_backdrop(_sparkGlass, _backdropHandle);
                if (bdRes != SGResult.Ok)
                {
                    throw new InvalidOperationException($"sg_set_backdrop after resize failed: {bdRes}");
                }
            }
        }
    }

    public void UploadRgba8Backdrop(ReadOnlySpan<byte> rgbaTopDown, int width, int height)
    {
        ObjectDisposedException.ThrowIf(_disposed, this);
        if (!IsInitialized)
        {
            throw new InvalidOperationException("SparkGlassHost is not initialized.");
        }
        int stride = width * 4;
        if (rgbaTopDown.Length < stride * height)
        {
            throw new ArgumentException("Backdrop buffer is smaller than width * height * 4.", nameof(rgbaTopDown));
        }

        MakeCurrent();
        ReleaseBackdrop();

        // Flip vertically to match OpenGL bottom-up texture orientation (matching examples/gtk_glarea.rs).
        byte[] flipped = new byte[stride * height];
        for (int row = 0; row < height; row++)
        {
            int srcOffset = row * stride;
            int dstOffset = (height - 1 - row) * stride;
            rgbaTopDown.Slice(srcOffset, stride).CopyTo(flipped.AsSpan(dstOffset, stride));
        }

        uint tex = 0;
        AngleEgl.glGenTextures(1, &tex);
        AngleEgl.glBindTexture(AngleEgl.GL_TEXTURE_2D, tex);
        fixed (byte* p = flipped)
        {
            AngleEgl.glTexImage2D(
                AngleEgl.GL_TEXTURE_2D,
                0,
                (int)AngleEgl.GL_RGBA,
                width,
                height,
                0,
                AngleEgl.GL_RGBA,
                AngleEgl.GL_UNSIGNED_BYTE,
                p);
        }
        AngleEgl.glTexParameteri(AngleEgl.GL_TEXTURE_2D, AngleEgl.GL_TEXTURE_MIN_FILTER, AngleEgl.GL_LINEAR);
        AngleEgl.glTexParameteri(AngleEgl.GL_TEXTURE_2D, AngleEgl.GL_TEXTURE_MAG_FILTER, AngleEgl.GL_LINEAR);
        AngleEgl.glTexParameteri(AngleEgl.GL_TEXTURE_2D, AngleEgl.GL_TEXTURE_WRAP_S, AngleEgl.GL_CLAMP_TO_EDGE);
        AngleEgl.glTexParameteri(AngleEgl.GL_TEXTURE_2D, AngleEgl.GL_TEXTURE_WRAP_T, AngleEgl.GL_CLAMP_TO_EDGE);
        AngleEgl.glBindTexture(AngleEgl.GL_TEXTURE_2D, 0);

        _backdropGlTex = tex;
        _backdropHandle = SparkGlassNative.sg_import_gl_texture(_sparkGlass, tex, width, height);
        if (_backdropHandle == 0)
        {
            throw new InvalidOperationException($"sg_import_gl_texture failed: {SparkGlassNative.GetLastError(_sparkGlass)}");
        }

        SGResult res = SparkGlassNative.sg_set_backdrop(_sparkGlass, _backdropHandle);
        if (res != SGResult.Ok)
        {
            throw new InvalidOperationException($"sg_set_backdrop failed: {res} ({SparkGlassNative.GetLastError(_sparkGlass)})");
        }
    }

    public void ImportD3D11Backdrop(nint d3d11Texture2D, int width, int height)
    {
        ObjectDisposedException.ThrowIf(_disposed, this);
        if (!IsInitialized)
        {
            throw new InvalidOperationException("SparkGlassHost is not initialized.");
        }

        MakeCurrent();
        ReleaseBackdrop();

        int* pbufAttribs = stackalloc int[]
        {
            AngleEgl.EGL_WIDTH, width,
            AngleEgl.EGL_HEIGHT, height,
            AngleEgl.EGL_TEXTURE_FORMAT, AngleEgl.EGL_TEXTURE_RGBA,
            AngleEgl.EGL_TEXTURE_TARGET, AngleEgl.EGL_TEXTURE_2D,
            AngleEgl.EGL_NONE,
        };
        _backdropPbuffer = AngleEgl.eglCreatePbufferFromClientBuffer(
            _eglDisplay,
            AngleEgl.EGL_D3D_TEXTURE_ANGLE,
            d3d11Texture2D,
            _eglConfig,
            pbufAttribs);
        if (_backdropPbuffer == 0)
        {
            throw new InvalidOperationException($"eglCreatePbufferFromClientBuffer (backdrop) failed: 0x{AngleEgl.eglGetError():X}");
        }

        uint tex = 0;
        AngleEgl.glGenTextures(1, &tex);
        AngleEgl.glBindTexture(AngleEgl.GL_TEXTURE_2D, tex);
        if (AngleEgl.eglBindTexImage(_eglDisplay, _backdropPbuffer, AngleEgl.EGL_BACK_BUFFER) == AngleEgl.EGL_FALSE)
        {
            throw new InvalidOperationException($"eglBindTexImage failed: 0x{AngleEgl.eglGetError():X}");
        }
        AngleEgl.glTexParameteri(AngleEgl.GL_TEXTURE_2D, AngleEgl.GL_TEXTURE_MIN_FILTER, AngleEgl.GL_LINEAR);
        AngleEgl.glTexParameteri(AngleEgl.GL_TEXTURE_2D, AngleEgl.GL_TEXTURE_MAG_FILTER, AngleEgl.GL_LINEAR);
        AngleEgl.glTexParameteri(AngleEgl.GL_TEXTURE_2D, AngleEgl.GL_TEXTURE_WRAP_S, AngleEgl.GL_CLAMP_TO_EDGE);
        AngleEgl.glTexParameteri(AngleEgl.GL_TEXTURE_2D, AngleEgl.GL_TEXTURE_WRAP_T, AngleEgl.GL_CLAMP_TO_EDGE);
        AngleEgl.glBindTexture(AngleEgl.GL_TEXTURE_2D, 0);

        _backdropGlTex = tex;
        _backdropHandle = SparkGlassNative.sg_import_gl_texture(_sparkGlass, tex, width, height);
        if (_backdropHandle == 0)
        {
            throw new InvalidOperationException($"sg_import_gl_texture failed: {SparkGlassNative.GetLastError(_sparkGlass)}");
        }

        SGResult res = SparkGlassNative.sg_set_backdrop(_sparkGlass, _backdropHandle);
        if (res != SGResult.Ok)
        {
            throw new InvalidOperationException($"sg_set_backdrop failed: {res} ({SparkGlassNative.GetLastError(_sparkGlass)})");
        }
    }

    public void RenderFrame(
        ReadOnlySpan<SGGlassElement> elements,
        GlassQuality quality = GlassQuality.High,
        bool reducedTransparency = false,
        bool reducedMotion = false)
    {
        ObjectDisposedException.ThrowIf(_disposed, this);
        if (!IsInitialized)
        {
            return;
        }

        MakeCurrent();

        fixed (SGGlassElement* pElements = elements)
        {
            SGFrame frame = new()
            {
                StructSize = (nuint)sizeof(SGFrame),
                Width = _widthPx,
                Height = _heightPx,
                Quality = (SGQuality)quality,
                ReducedTransparency = reducedTransparency ? (byte)1 : (byte)0,
                ReducedMotion = reducedMotion ? (byte)1 : (byte)0,
                Elements = pElements,
                ElementCount = (nuint)elements.Length,
            };

            SGResult renderRes = SparkGlassNative.sg_render_frame(_sparkGlass, &frame);
            if (renderRes != SGResult.Ok)
            {
                throw new InvalidOperationException($"sg_render_frame failed: {renderRes} ({SparkGlassNative.GetLastError(_sparkGlass)})");
            }
        }

        AngleEgl.glBindFramebuffer(AngleEgl.GL_FRAMEBUFFER, _hostFbo);
        SGResult presentRes = SparkGlassNative.sg_present(_sparkGlass, _widthPx, _heightPx);
        if (presentRes != SGResult.Ok)
        {
            AngleEgl.glBindFramebuffer(AngleEgl.GL_FRAMEBUFFER, 0);
            throw new InvalidOperationException($"sg_present failed: {presentRes} ({SparkGlassNative.GetLastError(_sparkGlass)})");
        }

        // Blit _hostFboTex -> default FBO 0 (D3D11 pbuffer) with Y inverted for top-down DXGI.
        AngleEgl.glBindFramebuffer(AngleEgl.GL_FRAMEBUFFER, 0);
        AngleEgl.glViewport(0, 0, _widthPx, _heightPx);
        AngleEgl.glDisable(AngleEgl.GL_BLEND);
        AngleEgl.glUseProgram(_blitProgram);
        AngleEgl.glActiveTexture(0x84C0); // GL_TEXTURE0
        AngleEgl.glBindTexture(AngleEgl.GL_TEXTURE_2D, _hostFboTex);
        AngleEgl.glUniform1i(_blitTexLoc, 0);
        AngleEgl.glBindVertexArray(_blitVao);
        AngleEgl.glDrawArrays(AngleEgl.GL_TRIANGLE_STRIP, 0, 4);
        AngleEgl.glBindVertexArray(0);
        AngleEgl.glBindTexture(AngleEgl.GL_TEXTURE_2D, 0);

        AngleEgl.glFlush();

        if (_swapChain != 0)
        {
            nint backBuffer = Direct3D11Interop.GetSwapChainBuffer(_swapChain, 0);
            try
            {
                Direct3D11Interop.CopyResource(_d3dContext, backBuffer, _renderTex);
            }
            finally
            {
                Direct3D11Interop.Release(ref backBuffer);
            }
            Direct3D11Interop.PresentSwapChain(_swapChain, 1, 0);
        }
    }

    /// <summary>
    /// Debug/verification readback of the currently rendered EGL surface in
    /// top-down RGBA8 layout (matching standard PNG row order).
    /// </summary>
    public byte[] ReadBackRgbaTopDown()
    {
        ObjectDisposedException.ThrowIf(_disposed, this);
        if (!IsInitialized)
        {
            throw new InvalidOperationException("SparkGlassHost is not initialized.");
        }

        MakeCurrent();
        AngleEgl.glFinish();

        int stride = _widthPx * 4;
        byte[] raw = new byte[stride * _heightPx];
        AngleEgl.glBindFramebuffer(AngleEgl.GL_FRAMEBUFFER, _hostFbo);
        fixed (byte* p = raw)
        {
            AngleEgl.glReadPixels(0, 0, _widthPx, _heightPx, AngleEgl.GL_RGBA, AngleEgl.GL_UNSIGNED_BYTE, p);
        }
        AngleEgl.glBindFramebuffer(AngleEgl.GL_FRAMEBUFFER, 0);

        byte[] topDown = new byte[raw.Length];
        for (int row = 0; row < _heightPx; row++)
        {
            int src = row * stride;
            int dst = (_heightPx - 1 - row) * stride;
            Buffer.BlockCopy(raw, src, topDown, dst, stride);
        }
        return topDown;
    }

    private void CreateHostBlitResources()
    {
        const string vs300 = "#version 300 es\nout vec2 v_uv;\nvoid main() {\n    vec2 pos = vec2((gl_VertexID & 1) * 2 - 1, (gl_VertexID >> 1) * 2 - 1);\n    v_uv = vec2(pos.x * 0.5 + 0.5, 0.5 - pos.y * 0.5);\n    gl_Position = vec4(pos, 0.0, 1.0);\n}\n";
        const string fs300 = "#version 300 es\nprecision mediump float;\nin vec2 v_uv;\nuniform sampler2D u_tex;\nout vec4 frag_color;\nvoid main() {\n    frag_color = texture(u_tex, v_uv);\n}\n";

        uint vs = CompileShader(AngleEgl.GL_VERTEX_SHADER, vs300);
        uint fs = CompileShader(AngleEgl.GL_FRAGMENT_SHADER, fs300);
        _blitProgram = AngleEgl.glCreateProgram();
        AngleEgl.glAttachShader(_blitProgram, vs);
        AngleEgl.glAttachShader(_blitProgram, fs);
        AngleEgl.glLinkProgram(_blitProgram);
        AngleEgl.glDeleteShader(vs);
        AngleEgl.glDeleteShader(fs);

        int linked = 0;
        AngleEgl.glGetProgramiv(_blitProgram, AngleEgl.GL_LINK_STATUS, &linked);
        if (linked == 0)
        {
            throw new InvalidOperationException("Failed to link host Y-flip blit program.");
        }

        byte[] uTex = System.Text.Encoding.ASCII.GetBytes("u_tex\0");
        fixed (byte* p = uTex)
        {
            _blitTexLoc = AngleEgl.glGetUniformLocation(_blitProgram, p);
        }

        uint vao = 0;
        AngleEgl.glGenVertexArrays(1, &vao);
        _blitVao = vao;
    }

    private static uint CompileShader(uint type, string source)
    {
        uint shader = AngleEgl.glCreateShader(type);
        byte[] bytes = System.Text.Encoding.UTF8.GetBytes(source + "\0");
        fixed (byte* p = bytes)
        {
            byte* ptr = p;
            int len = bytes.Length - 1;
            AngleEgl.glShaderSource(shader, 1, &ptr, &len);
        }
        AngleEgl.glCompileShader(shader);
        return shader;
    }

    private void CreateOrResizeHostFbo()
    {
        DestroyHostFbo();

        uint tex = 0;
        AngleEgl.glGenTextures(1, &tex);
        AngleEgl.glBindTexture(AngleEgl.GL_TEXTURE_2D, tex);
        AngleEgl.glTexImage2D(
            AngleEgl.GL_TEXTURE_2D, 0, (int)AngleEgl.GL_RGBA, _widthPx, _heightPx, 0,
            AngleEgl.GL_RGBA, AngleEgl.GL_UNSIGNED_BYTE, null);
        AngleEgl.glTexParameteri(AngleEgl.GL_TEXTURE_2D, AngleEgl.GL_TEXTURE_MIN_FILTER, AngleEgl.GL_LINEAR);
        AngleEgl.glTexParameteri(AngleEgl.GL_TEXTURE_2D, AngleEgl.GL_TEXTURE_MAG_FILTER, AngleEgl.GL_LINEAR);
        AngleEgl.glTexParameteri(AngleEgl.GL_TEXTURE_2D, AngleEgl.GL_TEXTURE_WRAP_S, AngleEgl.GL_CLAMP_TO_EDGE);
        AngleEgl.glTexParameteri(AngleEgl.GL_TEXTURE_2D, AngleEgl.GL_TEXTURE_WRAP_T, AngleEgl.GL_CLAMP_TO_EDGE);
        AngleEgl.glBindTexture(AngleEgl.GL_TEXTURE_2D, 0);
        _hostFboTex = tex;

        uint fbo = 0;
        AngleEgl.glGenFramebuffers(1, &fbo);
        AngleEgl.glBindFramebuffer(AngleEgl.GL_FRAMEBUFFER, fbo);
        AngleEgl.glFramebufferTexture2D(
            AngleEgl.GL_FRAMEBUFFER, AngleEgl.GL_COLOR_ATTACHMENT0, AngleEgl.GL_TEXTURE_2D, _hostFboTex, 0);
        uint status = AngleEgl.glCheckFramebufferStatus(AngleEgl.GL_FRAMEBUFFER);
        AngleEgl.glBindFramebuffer(AngleEgl.GL_FRAMEBUFFER, 0);
        if (status != AngleEgl.GL_FRAMEBUFFER_COMPLETE)
        {
            throw new InvalidOperationException($"Host FBO incomplete: 0x{status:X}");
        }
        _hostFbo = fbo;
    }

    private void DestroyHostFbo()
    {
        if (_hostFbo != 0)
        {
            uint fbo = _hostFbo;
            AngleEgl.glDeleteFramebuffers(1, &fbo);
            _hostFbo = 0;
        }
        if (_hostFboTex != 0)
        {
            uint tex = _hostFboTex;
            AngleEgl.glDeleteTextures(1, &tex);
            _hostFboTex = 0;
        }
    }

    private void ReleaseBackdrop()
    {
        if (_backdropHandle != 0 && _sparkGlass != 0)
        {
            SparkGlassNative.sg_release_texture(_sparkGlass, _backdropHandle);
            _backdropHandle = 0;
        }
        if (_backdropPbuffer != 0)
        {
            AngleEgl.eglReleaseTexImage(_eglDisplay, _backdropPbuffer, AngleEgl.EGL_BACK_BUFFER);
            AngleEgl.eglDestroySurface(_eglDisplay, _backdropPbuffer);
            _backdropPbuffer = 0;
        }
        if (_backdropGlTex != 0)
        {
            uint tex = _backdropGlTex;
            AngleEgl.glDeleteTextures(1, &tex);
            _backdropGlTex = 0;
        }
    }

    private void DisposeResources()
    {
        if (_eglDisplay != 0 && _eglSurface != 0 && _eglContext != 0)
        {
            AngleEgl.eglMakeCurrent(_eglDisplay, _eglSurface, _eglSurface, _eglContext);
        }

        ReleaseBackdrop();
        DestroyHostFbo();
        if (_blitProgram != 0)
        {
            AngleEgl.glDeleteProgram(_blitProgram);
            _blitProgram = 0;
        }
        if (_blitVao != 0)
        {
            uint vao = _blitVao;
            AngleEgl.glDeleteVertexArrays(1, &vao);
            _blitVao = 0;
        }

        if (_sparkGlass != 0)
        {
            SparkGlassNative.sg_destroy(_sparkGlass);
            _sparkGlass = 0;
        }

        if (_eglDisplay != 0)
        {
            AngleEgl.eglMakeCurrent(_eglDisplay, 0, 0, 0);
            if (_eglContext != 0)
            {
                AngleEgl.eglDestroyContext(_eglDisplay, _eglContext);
                _eglContext = 0;
            }
            if (_eglSurface != 0)
            {
                AngleEgl.eglDestroySurface(_eglDisplay, _eglSurface);
                _eglSurface = 0;
            }
            AngleEgl.eglTerminate(_eglDisplay);
            _eglDisplay = 0;
        }

        if (_eglDevice != 0)
        {
            AngleEgl.eglReleaseDeviceANGLE(_eglDevice);
            _eglDevice = 0;
        }

        if (_panel is not null && _swapChain != 0)
        {
            try
            {
                Direct3D11Interop.SetPanelSwapChain(_panel, 0);
            }
            catch
            {
                // Panel may already be torn down on window close.
            }
        }
        _panel = null;

        Direct3D11Interop.Release(ref _renderTex);
        Direct3D11Interop.Release(ref _swapChain);
        Direct3D11Interop.Release(ref _dxgiFactory);
        Direct3D11Interop.Release(ref _d3dContext);
        Direct3D11Interop.Release(ref _d3dDevice);
    }

    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }
        _disposed = true;
        DisposeResources();
        GC.SuppressFinalize(this);
    }
}
