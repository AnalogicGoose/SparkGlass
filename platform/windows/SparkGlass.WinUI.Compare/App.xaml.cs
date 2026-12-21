using Microsoft.UI.Xaml;

namespace SparkGlass.WinUI.Compare;

public partial class App : Application
{
    private Window? _window;

    public App()
    {
        InitializeComponent();
        UnhandledException += (_, e) =>
        {
            try
            {
                File.WriteAllText(
                    Path.Combine(Path.GetTempPath(), "sparkglass_winui_crash.log"),
                    e.Exception?.ToString() ?? e.Message);
            }
            catch
            {
                // Ignore logging failures.
            }
        };
    }

    protected override async void OnLaunched(LaunchActivatedEventArgs args)
    {
        string[] cmdArgs = Environment.GetCommandLineArgs();
        int verifyIdx = Array.IndexOf(cmdArgs, "--verify-capture");
        if (verifyIdx >= 0 && verifyIdx + 1 < cmdArgs.Length)
        {
            string outDir = cmdArgs[verifyIdx + 1];
            int exitCode = await RunHeadlessVerifyAsync(outDir);
            Environment.Exit(exitCode);
            return;
        }

        string? initialMode = null;
        int modeIdx = Array.IndexOf(cmdArgs, "--mode");
        if (modeIdx >= 0 && modeIdx + 1 < cmdArgs.Length)
        {
            initialMode = cmdArgs[modeIdx + 1];
        }

        _window = new MainWindow(initialMode);
        _window.Activate();
    }

    private static async Task<int> RunHeadlessVerifyAsync(string outDir)
    {
        try
        {
            Directory.CreateDirectory(outDir);
            const int width = 1280;
            const int height = 800;

            string bgPath = Path.Combine(AppContext.BaseDirectory, "assets", "image1.jpg");
            (byte[] bgRgba, int bgW, int bgH) = await ReferenceCaptureRunner.DecodeImageRgbaAsync(bgPath);

            using var host = new SparkGlassHost();
            host.Initialize(null, width, height, 1.0f, 1.0f);
            host.UploadRgba8Backdrop(bgRgba, bgW, bgH);

            var elements = ShowcaseScenes.Build(ShowcaseSceneKind.GoosicShell, width, height, true, 1.0f, 1.0f);
            host.RenderFrame(System.Runtime.InteropServices.CollectionsMarshal.AsSpan(elements));

            byte[] angleRgba = host.ReadBackRgbaTopDown();
            await ReferenceCaptureRunner.SaveRgbaPngAsync(Path.Combine(outDir, "winui_angle_goosic_shell.png"), angleRgba, width, height);

            (byte[] pureRgba, int pureW, int pureH) = await ReferenceCaptureRunner.CapturePureSparkGlassAsync(
                ShowcaseSceneKind.GoosicShell, width, height, true, 1.0f, 0, false, 1.0f);
            await ReferenceCaptureRunner.SaveRgbaPngAsync(Path.Combine(outDir, "pure_wgl_goosic_shell.png"), pureRgba, pureW, pureH);

            PixelDiffMetrics diff = ReferenceCaptureRunner.CompareRgba(pureRgba, angleRgba, width, height);
            string report = $"RMSE={diff.RmsePercent:F4}%\nMaxDelta={diff.MaxChannelDelta}\nWidth={width}\nHeight={height}\n";
            await File.WriteAllTextAsync(Path.Combine(outDir, "metrics.txt"), report);
            Console.WriteLine(report);
            return 0;
        }
        catch (Exception ex)
        {
            await File.WriteAllTextAsync(Path.Combine(outDir, "error.txt"), ex.ToString());
            Console.Error.WriteLine(ex);
            return 1;
        }
    }
}
