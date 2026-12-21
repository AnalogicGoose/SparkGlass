using System.Diagnostics;
using System.Globalization;
using System.Runtime.InteropServices.WindowsRuntime;
using Microsoft.UI.Xaml.Media.Imaging;
using Windows.Graphics.Imaging;
using Windows.Storage.Streams;

namespace SparkGlass.WinUI.Compare;

public readonly record struct PixelDiffMetrics(
    double RmsePercent,
    int MaxChannelDelta,
    byte[] HeatmapBgra);

public static class ReferenceCaptureRunner
{
    public static string? FindSandboxExe()
    {
        string baseDir = AppContext.BaseDirectory;
        string[] candidates =
        [
            Path.Combine(baseDir, "sandbox.exe"),
            Path.GetFullPath(Path.Combine(baseDir, "..", "..", "..", "..", "..", "..", "target", "release", "examples", "sandbox.exe")),
            Path.GetFullPath(Path.Combine(baseDir, "..", "..", "..", "..", "..", "..", "target", "debug", "examples", "sandbox.exe")),
            @"C:\Dev\SparkGlass\target\release\examples\sandbox.exe",
            @"C:\Dev\SparkGlass\target\debug\examples\sandbox.exe",
        ];
        return candidates.FirstOrDefault(File.Exists);
    }

    public static async Task<(byte[] Rgba, int Width, int Height)> CapturePureSparkGlassAsync(
        ShowcaseSceneKind scene,
        int width,
        int height,
        bool darkMode,
        float tint,
        int bgIndex,
        bool reducedTransparency,
        float scale,
        bool hidden = true)
    {
        string? exe = FindSandboxExe();
        if (exe is null)
        {
            throw new FileNotFoundException(
                "Could not locate sandbox.exe. Build it with: cargo build -p spark_glass --example sandbox --features test-features --release");
        }

        string tempPng = Path.Combine(Path.GetTempPath(), $"sparkglass_ref_{Guid.NewGuid():N}.png");
        try
        {
            var psi = new ProcessStartInfo(exe)
            {
                UseShellExecute = false,
                CreateNoWindow = true,
                WorkingDirectory = Path.GetDirectoryName(exe) ?? AppContext.BaseDirectory,
            };
            psi.Environment["SPARK_GLASS_SANDBOX_CAPTURE"] = tempPng;
            psi.Environment["SPARK_GLASS_SCENE"] = scene.EnvName();
            psi.Environment["SPARK_GLASS_DARK"] = darkMode ? "1" : "0";
            psi.Environment["SPARK_GLASS_TINT"] = tint.ToString("0.###", CultureInfo.InvariantCulture);
            psi.Environment["SPARK_GLASS_BG"] = bgIndex.ToString(CultureInfo.InvariantCulture);
            psi.Environment["SPARK_GLASS_RT"] = reducedTransparency ? "1" : "0";
            psi.Environment["SPARK_GLASS_WIDTH"] = width.ToString(CultureInfo.InvariantCulture);
            psi.Environment["SPARK_GLASS_HEIGHT"] = height.ToString(CultureInfo.InvariantCulture);
            psi.Environment["SPARK_GLASS_SCALE"] = scale.ToString("0.###", CultureInfo.InvariantCulture);
            if (hidden)
            {
                psi.Environment["SPARK_GLASS_HIDDEN"] = "1";
            }

            using Process proc = Process.Start(psi)
                ?? throw new InvalidOperationException("Failed to start sandbox.exe.");
            await proc.WaitForExitAsync().ConfigureAwait(false);
            if (proc.ExitCode != 0 || !File.Exists(tempPng))
            {
                throw new InvalidOperationException($"sandbox.exe exited with code {proc.ExitCode} without writing {tempPng}.");
            }

            return await DecodeImageRgbaAsync(tempPng).ConfigureAwait(false);
        }
        finally
        {
            try
            {
                if (File.Exists(tempPng))
                {
                    File.Delete(tempPng);
                }
            }
            catch
            {
                // Ignore temp cleanup failure.
            }
        }
    }

    public static async Task<(byte[] Rgba, int Width, int Height)> DecodeImageRgbaAsync(string filePath)
    {
        byte[] bytes = await File.ReadAllBytesAsync(filePath).ConfigureAwait(false);
        using var stream = new InMemoryRandomAccessStream();
        await stream.WriteAsync(bytes.AsBuffer());
        stream.Seek(0);

        BitmapDecoder decoder = await BitmapDecoder.CreateAsync(stream);
        PixelDataProvider pixelData = await decoder.GetPixelDataAsync(
            BitmapPixelFormat.Rgba8,
            BitmapAlphaMode.Straight,
            new BitmapTransform(),
            ExifOrientationMode.IgnoreExifOrientation,
            ColorManagementMode.DoNotColorManage);

        byte[] rgba = pixelData.DetachPixelData();
        return (rgba, (int)decoder.PixelWidth, (int)decoder.PixelHeight);
    }

    public static async Task SaveRgbaPngAsync(string filePath, byte[] rgbaTopDown, int width, int height)
    {
        string? dir = Path.GetDirectoryName(filePath);
        if (!string.IsNullOrEmpty(dir))
        {
            Directory.CreateDirectory(dir);
        }

        using var stream = new InMemoryRandomAccessStream();
        BitmapEncoder encoder = await BitmapEncoder.CreateAsync(BitmapEncoder.PngEncoderId, stream);
        encoder.SetPixelData(
            BitmapPixelFormat.Rgba8,
            BitmapAlphaMode.Straight,
            (uint)width,
            (uint)height,
            96.0,
            96.0,
            rgbaTopDown);
        await encoder.FlushAsync();

        stream.Seek(0);
        byte[] encoded = new byte[stream.Size];
        await stream.ReadAsync(encoded.AsBuffer(), (uint)encoded.Length, InputStreamOptions.None);
        await File.WriteAllBytesAsync(filePath, encoded).ConfigureAwait(false);
    }

    public static PixelDiffMetrics CompareRgba(ReadOnlySpan<byte> a, ReadOnlySpan<byte> b, int width, int height)
    {
        int pixelCount = width * height;
        int len = pixelCount * 4;
        if (a.Length < len || b.Length < len)
        {
            throw new ArgumentException("Image buffers do not match expected dimensions.");
        }

        double sumSq = 0.0;
        int maxDelta = 0;
        byte[] heatmap = new byte[len];

        for (int i = 0; i < len; i += 4)
        {
            int dr = Math.Abs(a[i] - b[i]);
            int dg = Math.Abs(a[i + 1] - b[i + 1]);
            int db = Math.Abs(a[i + 2] - b[i + 2]);
            sumSq += (dr * dr + dg * dg + db * db) / (255.0 * 255.0);
            int localMax = Math.Max(dr, Math.Max(dg, db));
            if (localMax > maxDelta)
            {
                maxDelta = localMax;
            }

            // 8x amplified BGRA8 heatmap
            int ampR = Math.Min(255, dr * 8);
            int ampG = Math.Min(255, dg * 8);
            int ampB = Math.Min(255, db * 8);
            heatmap[i] = (byte)ampB;
            heatmap[i + 1] = (byte)ampG;
            heatmap[i + 2] = (byte)ampR;
            heatmap[i + 3] = 255;
        }

        double rmse = Math.Sqrt(sumSq / (pixelCount * 3.0)) * 100.0;
        return new PixelDiffMetrics(rmse, maxDelta, heatmap);
    }

    public static WriteableBitmap CreateBitmapFromRgba(byte[] rgba, int width, int height)
    {
        var bmp = new WriteableBitmap(width, height);
        byte[] bgra = new byte[width * height * 4];
        for (int i = 0; i < bgra.Length; i += 4)
        {
            bgra[i] = rgba[i + 2];
            bgra[i + 1] = rgba[i + 1];
            bgra[i + 2] = rgba[i];
            bgra[i + 3] = 255;
        }
        using Stream s = bmp.PixelBuffer.AsStream();
        s.Write(bgra, 0, bgra.Length);
        bmp.Invalidate();
        return bmp;
    }

    public static WriteableBitmap CreateBitmapFromBgra(byte[] bgra, int width, int height)
    {
        var bmp = new WriteableBitmap(width, height);
        using Stream s = bmp.PixelBuffer.AsStream();
        s.Write(bgra, 0, bgra.Length);
        bmp.Invalidate();
        return bmp;
    }
}
