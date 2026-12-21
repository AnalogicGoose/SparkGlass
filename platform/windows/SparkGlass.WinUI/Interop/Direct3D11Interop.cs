using System.Runtime.InteropServices;
using Microsoft.UI.Xaml.Controls;
using WinRT;

namespace SparkGlass.WinUI.Interop;

internal static unsafe class Direct3D11Interop
{
    public const int D3D_DRIVER_TYPE_HARDWARE = 1;
    public const uint D3D11_SDK_VERSION = 7;
    public const uint D3D11_CREATE_DEVICE_BGRA_SUPPORT = 0x20;
    public const uint D3D11_BIND_SHADER_RESOURCE = 0x08;
    public const uint D3D11_BIND_RENDER_TARGET = 0x20;
    public const uint DXGI_FORMAT_B8G8R8A8_UNORM = 87;
    public const uint DXGI_USAGE_RENDER_TARGET_OUTPUT = 0x20;
    public const uint DXGI_SCALING_STRETCH = 0;
    public const uint DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL = 3;
    public const uint DXGI_ALPHA_MODE_PREMULTIPLIED = 1;
    public const uint DXGI_ALPHA_MODE_IGNORE = 3;

    public static readonly Guid IID_IDXGIDevice = new("54ec77fa-1377-44e6-8c32-88fd5f44c84c");
    public static readonly Guid IID_IDXGIFactory2 = new("50c83a1c-e072-4c48-87b0-3630fa36a6d0");
    public static readonly Guid IID_ID3D11Texture2D = new("6f15aaf2-d208-4e89-9ab4-489535d34f9c");
    public static readonly Guid IID_IDXGISwapChain2 = new("a8be2ac4-199f-4946-b331-79599fb98de7");
    public static readonly Guid IID_ISwapChainPanelNative = new("63aad0b8-7c24-40ff-85a8-640d944cc325");

    [StructLayout(LayoutKind.Sequential)]
    public struct D3D11_TEXTURE2D_DESC
    {
        public uint Width;
        public uint Height;
        public uint MipLevels;
        public uint ArraySize;
        public uint Format;
        public uint SampleCount;
        public uint SampleQuality;
        public uint Usage;
        public uint BindFlags;
        public uint CPUAccessFlags;
        public uint MiscFlags;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct DXGI_SWAP_CHAIN_DESC1
    {
        public uint Width;
        public uint Height;
        public uint Format;
        public int Stereo;
        public uint SampleCount;
        public uint SampleQuality;
        public uint BufferUsage;
        public uint BufferCount;
        public uint Scaling;
        public uint SwapEffect;
        public uint AlphaMode;
        public uint Flags;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct DXGI_MATRIX_3X2_F
    {
        public float _11;
        public float _12;
        public float _21;
        public float _22;
        public float _31;
        public float _32;
    }

    [DllImport("d3d11.dll", ExactSpelling = true)]
    public static extern int D3D11CreateDevice(
        nint pAdapter,
        int driverType,
        nint software,
        uint flags,
        int* pFeatureLevels,
        uint featureLevels,
        uint sdkVersion,
        nint* ppDevice,
        int* pFeatureLevel,
        nint* ppImmediateContext);

    private static nint* Vtbl(nint comPtr) => *(nint**)comPtr;

    public static void Release(ref nint comPtr)
    {
        if (comPtr != 0)
        {
            ((delegate* unmanaged[Stdcall]<nint, uint>)Vtbl(comPtr)[2])(comPtr);
            comPtr = 0;
        }
    }

    public static nint QueryInterface(nint comPtr, in Guid iid)
    {
        fixed (Guid* pIid = &iid)
        {
            nint result = 0;
            int hr = ((delegate* unmanaged[Stdcall]<nint, Guid*, nint*, int>)Vtbl(comPtr)[0])(comPtr, pIid, &result);
            Marshal.ThrowExceptionForHR(hr);
            return result;
        }
    }

    public static nint CreateTexture2D(nint d3dDevice, uint width, uint height, uint bindFlags, uint format = DXGI_FORMAT_B8G8R8A8_UNORM)
    {
        var desc = new D3D11_TEXTURE2D_DESC
        {
            Width = width,
            Height = height,
            MipLevels = 1,
            ArraySize = 1,
            Format = format,
            SampleCount = 1,
            SampleQuality = 0,
            Usage = 0,
            BindFlags = bindFlags,
            CPUAccessFlags = 0,
            MiscFlags = 0,
        };
        nint tex = 0;
        // ID3D11Device::CreateTexture2D is vtable slot 5.
        int hr = ((delegate* unmanaged[Stdcall]<nint, D3D11_TEXTURE2D_DESC*, nint, nint*, int>)Vtbl(d3dDevice)[5])(
            d3dDevice, &desc, 0, &tex);
        Marshal.ThrowExceptionForHR(hr);
        return tex;
    }

    public static void CopyResource(nint d3dContext, nint dstResource, nint srcResource)
    {
        // ID3D11DeviceContext::CopyResource is vtable slot 47.
        ((delegate* unmanaged[Stdcall]<nint, nint, nint, void>)Vtbl(d3dContext)[47])(d3dContext, dstResource, srcResource);
    }

    public static void FlushContext(nint d3dContext)
    {
        // ID3D11DeviceContext::Flush is vtable slot 111.
        ((delegate* unmanaged[Stdcall]<nint, void>)Vtbl(d3dContext)[111])(d3dContext);
    }

    public static nint GetDxgiFactory2(nint d3dDevice)
    {
        nint dxgiDevice = QueryInterface(d3dDevice, IID_IDXGIDevice);
        nint adapter = 0;
        nint factory = 0;
        try
        {
            // IDXGIDevice::GetAdapter is vtable slot 7.
            int hr = ((delegate* unmanaged[Stdcall]<nint, nint*, int>)Vtbl(dxgiDevice)[7])(dxgiDevice, &adapter);
            Marshal.ThrowExceptionForHR(hr);

            Guid iidFactory = IID_IDXGIFactory2;
            // IDXGIObject::GetParent is vtable slot 6.
            hr = ((delegate* unmanaged[Stdcall]<nint, Guid*, nint*, int>)Vtbl(adapter)[6])(adapter, &iidFactory, &factory);
            Marshal.ThrowExceptionForHR(hr);
            return factory;
        }
        finally
        {
            Release(ref adapter);
            Release(ref dxgiDevice);
        }
    }

    public static nint CreateSwapChainForComposition(nint factory2, nint d3dDevice, uint width, uint height)
    {
        var desc = new DXGI_SWAP_CHAIN_DESC1
        {
            Width = width,
            Height = height,
            Format = DXGI_FORMAT_B8G8R8A8_UNORM,
            Stereo = 0,
            SampleCount = 1,
            SampleQuality = 0,
            BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount = 2,
            Scaling = DXGI_SCALING_STRETCH,
            SwapEffect = DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode = DXGI_ALPHA_MODE_PREMULTIPLIED,
            Flags = 0,
        };
        nint swapChain = 0;
        // IDXGIFactory2::CreateSwapChainForComposition is vtable slot 24.
        int hr = ((delegate* unmanaged[Stdcall]<nint, nint, DXGI_SWAP_CHAIN_DESC1*, nint, nint*, int>)Vtbl(factory2)[24])(
            factory2, d3dDevice, &desc, 0, &swapChain);
        Marshal.ThrowExceptionForHR(hr);
        return swapChain;
    }

    public static nint GetSwapChainBuffer(nint swapChain, uint bufferIndex)
    {
        Guid iid = IID_ID3D11Texture2D;
        nint tex = 0;
        // IDXGISwapChain::GetBuffer is vtable slot 9.
        int hr = ((delegate* unmanaged[Stdcall]<nint, uint, Guid*, nint*, int>)Vtbl(swapChain)[9])(
            swapChain, bufferIndex, &iid, &tex);
        Marshal.ThrowExceptionForHR(hr);
        return tex;
    }

    public static void PresentSwapChain(nint swapChain, uint syncInterval = 1, uint flags = 0)
    {
        // IDXGISwapChain::Present is vtable slot 8.
        int hr = ((delegate* unmanaged[Stdcall]<nint, uint, uint, int>)Vtbl(swapChain)[8])(swapChain, syncInterval, flags);
        Marshal.ThrowExceptionForHR(hr);
    }

    public static void ResizeSwapChainBuffers(nint swapChain, uint width, uint height)
    {
        // IDXGISwapChain::ResizeBuffers is vtable slot 13.
        int hr = ((delegate* unmanaged[Stdcall]<nint, uint, uint, uint, uint, uint, int>)Vtbl(swapChain)[13])(
            swapChain, 2, width, height, DXGI_FORMAT_B8G8R8A8_UNORM, 0);
        Marshal.ThrowExceptionForHR(hr);
    }

    public static void SetSwapChainScale(nint swapChain, float scaleX, float scaleY)
    {
        nint swapChain2 = QueryInterface(swapChain, IID_IDXGISwapChain2);
        try
        {
            var matrix = new DXGI_MATRIX_3X2_F
            {
                _11 = 1.0f / Math.Max(scaleX, 1.0f),
                _22 = 1.0f / Math.Max(scaleY, 1.0f),
            };
            // IDXGISwapChain2::SetMatrixTransform is vtable slot 33.
            int hr = ((delegate* unmanaged[Stdcall]<nint, DXGI_MATRIX_3X2_F*, int>)Vtbl(swapChain2)[33])(
                swapChain2, &matrix);
            Marshal.ThrowExceptionForHR(hr);
        }
        finally
        {
            Release(ref swapChain2);
        }
    }

    public static void SetPanelSwapChain(SwapChainPanel panel, nint swapChain)
    {
        nint panelPtr = ((IWinRTObject)panel).NativeObject.ThisPtr;
        nint nativePanel = QueryInterface(panelPtr, IID_ISwapChainPanelNative);
        try
        {
            // ISwapChainPanelNative::SetSwapChain is vtable slot 3.
            int hr = ((delegate* unmanaged[Stdcall]<nint, nint, int>)Vtbl(nativePanel)[3])(nativePanel, swapChain);
            Marshal.ThrowExceptionForHR(hr);
        }
        finally
        {
            Release(ref nativePanel);
        }
    }
}
