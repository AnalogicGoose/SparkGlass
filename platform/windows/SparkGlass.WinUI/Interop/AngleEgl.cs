using System.Runtime.InteropServices;

namespace SparkGlass.WinUI.Interop;

internal static unsafe class AngleEgl
{
    public const int EGL_FALSE = 0;
    public const int EGL_TRUE = 1;
    public const int EGL_NONE = 0x3038;
    public const int EGL_NO_TEXTURE = 0x305C;
    public const int EGL_TEXTURE_RGBA = 0x305E;
    public const int EGL_TEXTURE_2D = 0x305F;
    public const int EGL_BACK_BUFFER = 0x3084;
    public const int EGL_ALPHA_SIZE = 0x3021;
    public const int EGL_BLUE_SIZE = 0x3022;
    public const int EGL_GREEN_SIZE = 0x3023;
    public const int EGL_RED_SIZE = 0x3024;
    public const int EGL_SURFACE_TYPE = 0x3033;
    public const int EGL_PBUFFER_BIT = 0x0001;
    public const int EGL_RENDERABLE_TYPE = 0x3040;
    public const int EGL_OPENGL_ES3_BIT = 0x0040;
    public const int EGL_TEXTURE_FORMAT = 0x3080;
    public const int EGL_TEXTURE_TARGET = 0x3081;
    public const int EGL_WIDTH = 0x3057;
    public const int EGL_HEIGHT = 0x3056;
    public const int EGL_OPENGL_ES_API = 0x30A0;
    public const int EGL_CONTEXT_CLIENT_VERSION = 0x3098;
    public const int EGL_PLATFORM_DEVICE_EXT = 0x313F;
    public const int EGL_D3D11_DEVICE_ANGLE = 0x33A1;
    public const int EGL_D3D_TEXTURE_ANGLE = 0x33A3;

    public const uint GL_TEXTURE_2D = 0x0DE1;
    public const uint GL_RGBA = 0x1908;
    public const uint GL_UNSIGNED_BYTE = 0x1401;
    public const uint GL_TEXTURE_MAG_FILTER = 0x2800;
    public const uint GL_TEXTURE_MIN_FILTER = 0x2801;
    public const uint GL_TEXTURE_WRAP_S = 0x2802;
    public const uint GL_TEXTURE_WRAP_T = 0x2803;
    public const int GL_LINEAR = 0x2601;
    public const int GL_CLAMP_TO_EDGE = 0x812F;
    public const uint GL_FRAMEBUFFER = 0x8D40;
    public const uint GL_COLOR_ATTACHMENT0 = 0x8CE0;
    public const uint GL_FRAMEBUFFER_COMPLETE = 0x8CD5;
    public const uint GL_VERTEX_SHADER = 0x8B31;
    public const uint GL_FRAGMENT_SHADER = 0x8B30;
    public const uint GL_COMPILE_STATUS = 0x8B81;
    public const uint GL_LINK_STATUS = 0x8B82;
    public const uint GL_TRIANGLE_STRIP = 0x0005;
    public const uint GL_BLEND = 0x0BE2;

    public static readonly nint LibraryHandle = LoadAngleLibrary();

    private static nint LoadAngleLibrary()
    {
        string baseDir = AppContext.BaseDirectory;
        string[] candidates =
        [
            Path.Combine(baseDir, "av_libglesv2.dll"),
            Path.Combine(baseDir, "runtimes", "win-x64", "native", "av_libglesv2.dll"),
            Path.Combine(baseDir, "libGLESv2.dll"),
        ];
        foreach (string path in candidates)
        {
            if (File.Exists(path) && NativeLibrary.TryLoad(path, out nint handle))
            {
                return handle;
            }
        }
        if (NativeLibrary.TryLoad("av_libglesv2.dll", out nint fallback))
        {
            return fallback;
        }
        throw new DllNotFoundException(
            $"Could not locate ANGLE library av_libglesv2.dll under {baseDir}. Ensure Avalonia.Angle.Windows.Natives is restored.");
    }

    private static T GetExport<T>(string name) where T : Delegate
    {
        if (NativeLibrary.TryGetExport(LibraryHandle, name, out nint ptr))
        {
            return Marshal.GetDelegateForFunctionPointer<T>(ptr);
        }
        if (name.StartsWith("egl", StringComparison.Ordinal) &&
            NativeLibrary.TryGetExport(LibraryHandle, "EGL_" + name[3..], out nint altPtr))
        {
            return Marshal.GetDelegateForFunctionPointer<T>(altPtr);
        }
        throw new EntryPointNotFoundException($"Export '{name}' not found in ANGLE library.");
    }

    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate int EglInitializeDelegate(nint display, int* major, int* minor);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate int EglTerminateDelegate(nint display);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate int EglChooseConfigDelegate(nint display, int* attribList, nint* configs, int configSize, int* numConfig);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate int EglBindApiDelegate(uint api);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate nint EglCreateContextDelegate(nint display, nint config, nint shareContext, int* attribList);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate int EglDestroyContextDelegate(nint display, nint context);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate int EglMakeCurrentDelegate(nint display, nint draw, nint read, nint context);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate nint EglCreatePbufferFromClientBufferDelegate(nint display, uint buftype, nint buffer, nint config, int* attribList);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate int EglDestroySurfaceDelegate(nint display, nint surface);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate int EglBindTexImageDelegate(nint display, nint surface, int buffer);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate int EglReleaseTexImageDelegate(nint display, nint surface, int buffer);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate int EglGetErrorDelegate();
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate nint EglGetProcAddressDelegate(byte* procName);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate nint EglCreateDeviceAngleDelegate(int deviceType, nint nativeDevice, nint* attribList);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate int EglReleaseDeviceAngleDelegate(nint device);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate nint EglGetPlatformDisplayExtDelegate(uint platform, nint nativeDisplay, nint* attribList);

    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlGenTexturesDelegate(int n, uint* textures);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlDeleteTexturesDelegate(int n, uint* textures);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlBindTextureDelegate(uint target, uint texture);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlTexImage2DDelegate(uint target, int level, int internalformat, int width, int height, int border, uint format, uint type, void* pixels);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlTexParameteriDelegate(uint target, uint pname, int param);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlFlushDelegate();
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlFinishDelegate();
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlReadPixelsDelegate(int x, int y, int width, int height, uint format, uint type, void* pixels);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlViewportDelegate(int x, int y, int width, int height);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlDisableDelegate(uint cap);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlBindFramebufferDelegate(uint target, uint framebuffer);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlGenFramebuffersDelegate(int n, uint* framebuffers);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlDeleteFramebuffersDelegate(int n, uint* framebuffers);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlFramebufferTexture2DDelegate(uint target, uint attachment, uint textarget, uint texture, int level);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate uint GlCheckFramebufferStatusDelegate(uint target);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate uint GlCreateShaderDelegate(uint type);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlDeleteShaderDelegate(uint shader);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlShaderSourceDelegate(uint shader, int count, byte** str, int* length);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlCompileShaderDelegate(uint shader);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate uint GlCreateProgramDelegate();
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlDeleteProgramDelegate(uint program);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlAttachShaderDelegate(uint program, uint shader);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlLinkProgramDelegate(uint program);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlUseProgramDelegate(uint program);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate int GlGetUniformLocationDelegate(uint program, byte* name);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlUniform1iDelegate(int location, int v0);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlGenVertexArraysDelegate(int n, uint* arrays);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlDeleteVertexArraysDelegate(int n, uint* arrays);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlBindVertexArrayDelegate(uint array);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlDrawArraysDelegate(uint mode, int first, int count);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate uint GlGetErrorDelegate();
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlGetProgramivDelegate(uint program, uint pname, int* param);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    public delegate void GlActiveTextureDelegate(uint texture);

    public static readonly EglInitializeDelegate eglInitialize = GetExport<EglInitializeDelegate>("eglInitialize");
    public static readonly EglTerminateDelegate eglTerminate = GetExport<EglTerminateDelegate>("eglTerminate");
    public static readonly EglChooseConfigDelegate eglChooseConfig = GetExport<EglChooseConfigDelegate>("eglChooseConfig");
    public static readonly EglBindApiDelegate eglBindAPI = GetExport<EglBindApiDelegate>("eglBindAPI");
    public static readonly EglCreateContextDelegate eglCreateContext = GetExport<EglCreateContextDelegate>("eglCreateContext");
    public static readonly EglDestroyContextDelegate eglDestroyContext = GetExport<EglDestroyContextDelegate>("eglDestroyContext");
    public static readonly EglMakeCurrentDelegate eglMakeCurrent = GetExport<EglMakeCurrentDelegate>("eglMakeCurrent");
    public static readonly EglCreatePbufferFromClientBufferDelegate eglCreatePbufferFromClientBuffer = GetExport<EglCreatePbufferFromClientBufferDelegate>("eglCreatePbufferFromClientBuffer");
    public static readonly EglDestroySurfaceDelegate eglDestroySurface = GetExport<EglDestroySurfaceDelegate>("eglDestroySurface");
    public static readonly EglBindTexImageDelegate eglBindTexImage = GetExport<EglBindTexImageDelegate>("eglBindTexImage");
    public static readonly EglReleaseTexImageDelegate eglReleaseTexImage = GetExport<EglReleaseTexImageDelegate>("eglReleaseTexImage");
    public static readonly EglGetErrorDelegate eglGetError = GetExport<EglGetErrorDelegate>("eglGetError");
    public static readonly EglGetProcAddressDelegate eglGetProcAddress = GetExport<EglGetProcAddressDelegate>("eglGetProcAddress");

    public static readonly EglCreateDeviceAngleDelegate eglCreateDeviceANGLE = GetEglExt<EglCreateDeviceAngleDelegate>("eglCreateDeviceANGLE");
    public static readonly EglReleaseDeviceAngleDelegate eglReleaseDeviceANGLE = GetEglExt<EglReleaseDeviceAngleDelegate>("eglReleaseDeviceANGLE");
    public static readonly EglGetPlatformDisplayExtDelegate eglGetPlatformDisplayEXT = GetEglExt<EglGetPlatformDisplayExtDelegate>("eglGetPlatformDisplayEXT");

    public static readonly GlGenTexturesDelegate glGenTextures = GetExport<GlGenTexturesDelegate>("glGenTextures");
    public static readonly GlDeleteTexturesDelegate glDeleteTextures = GetExport<GlDeleteTexturesDelegate>("glDeleteTextures");
    public static readonly GlBindTextureDelegate glBindTexture = GetExport<GlBindTextureDelegate>("glBindTexture");
    public static readonly GlTexImage2DDelegate glTexImage2D = GetExport<GlTexImage2DDelegate>("glTexImage2D");
    public static readonly GlTexParameteriDelegate glTexParameteri = GetExport<GlTexParameteriDelegate>("glTexParameteri");
    public static readonly GlFlushDelegate glFlush = GetExport<GlFlushDelegate>("glFlush");
    public static readonly GlFinishDelegate glFinish = GetExport<GlFinishDelegate>("glFinish");
    public static readonly GlReadPixelsDelegate glReadPixels = GetExport<GlReadPixelsDelegate>("glReadPixels");
    public static readonly GlViewportDelegate glViewport = GetExport<GlViewportDelegate>("glViewport");
    public static readonly GlDisableDelegate glDisable = GetExport<GlDisableDelegate>("glDisable");
    public static readonly GlBindFramebufferDelegate glBindFramebuffer = GetExport<GlBindFramebufferDelegate>("glBindFramebuffer");
    public static readonly GlGenFramebuffersDelegate glGenFramebuffers = GetExport<GlGenFramebuffersDelegate>("glGenFramebuffers");
    public static readonly GlDeleteFramebuffersDelegate glDeleteFramebuffers = GetExport<GlDeleteFramebuffersDelegate>("glDeleteFramebuffers");
    public static readonly GlFramebufferTexture2DDelegate glFramebufferTexture2D = GetExport<GlFramebufferTexture2DDelegate>("glFramebufferTexture2D");
    public static readonly GlCheckFramebufferStatusDelegate glCheckFramebufferStatus = GetExport<GlCheckFramebufferStatusDelegate>("glCheckFramebufferStatus");
    public static readonly GlCreateShaderDelegate glCreateShader = GetExport<GlCreateShaderDelegate>("glCreateShader");
    public static readonly GlDeleteShaderDelegate glDeleteShader = GetExport<GlDeleteShaderDelegate>("glDeleteShader");
    public static readonly GlShaderSourceDelegate glShaderSource = GetExport<GlShaderSourceDelegate>("glShaderSource");
    public static readonly GlCompileShaderDelegate glCompileShader = GetExport<GlCompileShaderDelegate>("glCompileShader");
    public static readonly GlCreateProgramDelegate glCreateProgram = GetExport<GlCreateProgramDelegate>("glCreateProgram");
    public static readonly GlDeleteProgramDelegate glDeleteProgram = GetExport<GlDeleteProgramDelegate>("glDeleteProgram");
    public static readonly GlAttachShaderDelegate glAttachShader = GetExport<GlAttachShaderDelegate>("glAttachShader");
    public static readonly GlLinkProgramDelegate glLinkProgram = GetExport<GlLinkProgramDelegate>("glLinkProgram");
    public static readonly GlUseProgramDelegate glUseProgram = GetExport<GlUseProgramDelegate>("glUseProgram");
    public static readonly GlGetUniformLocationDelegate glGetUniformLocation = GetExport<GlGetUniformLocationDelegate>("glGetUniformLocation");
    public static readonly GlUniform1iDelegate glUniform1i = GetExport<GlUniform1iDelegate>("glUniform1i");
    public static readonly GlGenVertexArraysDelegate glGenVertexArrays = GetExport<GlGenVertexArraysDelegate>("glGenVertexArrays");
    public static readonly GlDeleteVertexArraysDelegate glDeleteVertexArrays = GetExport<GlDeleteVertexArraysDelegate>("glDeleteVertexArrays");
    public static readonly GlBindVertexArrayDelegate glBindVertexArray = GetExport<GlBindVertexArrayDelegate>("glBindVertexArray");
    public static readonly GlDrawArraysDelegate glDrawArrays = GetExport<GlDrawArraysDelegate>("glDrawArrays");
    public static readonly GlGetErrorDelegate glGetError = GetExport<GlGetErrorDelegate>("glGetError");
    public static readonly GlGetProgramivDelegate glGetProgramiv = GetExport<GlGetProgramivDelegate>("glGetProgramiv");
    public static readonly GlActiveTextureDelegate glActiveTexture = GetExport<GlActiveTextureDelegate>("glActiveTexture");

    private static T GetEglExt<T>(string name) where T : Delegate
    {
        if (NativeLibrary.TryGetExport(LibraryHandle, name, out nint direct))
        {
            return Marshal.GetDelegateForFunctionPointer<T>(direct);
        }
        byte[] utf8 = System.Text.Encoding.ASCII.GetBytes(name + "\0");
        fixed (byte* p = utf8)
        {
            nint ptr = eglGetProcAddress(p);
            if (ptr == 0)
            {
                throw new EntryPointNotFoundException($"EGL extension '{name}' not available in ANGLE.");
            }
            return Marshal.GetDelegateForFunctionPointer<T>(ptr);
        }
    }

    public static nint ResolveGlProc(byte* name)
    {
        string? proc = Marshal.PtrToStringAnsi((nint)name);
        if (proc is not null && NativeLibrary.TryGetExport(LibraryHandle, proc, out nint direct))
        {
            return direct;
        }
        return eglGetProcAddress(name);
    }
}
