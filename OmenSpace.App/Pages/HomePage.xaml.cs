using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media.Imaging;
using Microsoft.Win32;
using OmenSpace_App.Helpers;
using OmenSpace.Core.Models;

namespace OmenSpace_App.Pages;

public sealed partial class HomePage : Page
{
    public HomePage()
    {
        InitializeComponent();
        LoadSystemDeviceData();
        Loaded += OnLoaded;
        Unloaded += OnUnloaded;
    }

    private void OnLoaded(object sender, RoutedEventArgs args)
    {
        ShowWaiting();
        App.IpcClient.TelemetryReceived += OnTelemetry;
        App.IpcClient.Disconnected += OnDisconnected;
    }

    private void OnUnloaded(object sender, RoutedEventArgs args)
    {
        App.IpcClient.TelemetryReceived -= OnTelemetry;
        App.IpcClient.Disconnected -= OnDisconnected;
    }

    private void OnDisconnected(object? sender, EventArgs args) =>
        DispatcherQueue.TryEnqueue(ShowWaiting);

    private void ShowWaiting()
    {
        Status.Text = ResourceHelper.GetString("DashboardWaiting");
        LiveDot.Visibility = Visibility.Collapsed;
        CpuTempText.Text = GpuTempText.Text = CpuUsageText.Text = GpuUsageText.Text = "—";
        CpuFanText.Text = GpuFanText.Text = "— RPM";
        CpuBar.Value = GpuBar.Value = 0;
        ModeText.Text = "";
    }

    private static string Temperature(float value) => value is >= 10 and <= 115 ? $"{value:F0}°C" : "—";

    private static void DisplayLoad(float value, TextBlock label, ProgressBar bar)
    {
        bool valid = value is >= 0 and <= 100;
        label.Text = valid ? $"{value:F0}%" : "—";
        bar.Value = valid ? value : 0;
    }

    private void OnTelemetry(object? sender, Helpers.TelemetryData data)
    {
        DispatcherQueue.TryEnqueue(() =>
        {
            if (!IsLoaded) return;
            Status.Text = ResourceHelper.GetString("DashboardLive");
            LiveDot.Visibility = Visibility.Visible;
            CpuTempText.Text = Temperature(data.CpuTemp);
            GpuTempText.Text = Temperature(data.GpuTemp);
            DisplayLoad(data.CpuLoad, CpuUsageText, CpuBar);
            DisplayLoad(data.GpuLoad, GpuUsageText, GpuBar);
            CpuFanText.Text = TelemetryDisplayHelper.FormatFanRpm(data.CpuFanRpm, data.CpuFanState);
            GpuFanText.Text = TelemetryDisplayHelper.FormatFanRpm(data.GpuFanRpm, data.GpuFanState);
            string profile = data.ActiveProfile switch
            {
                (int)ThermalProfile.Performance => "Performance",
                (int)ThermalProfile.Quiet => "Quiet",
                (int)ThermalProfile.Default => "Balanced",
                _ => "Unknown"
            };
            string fan = data.ActiveFanMode switch
            {
                0 => "Auto", 1 => "Preset", 2 => "Max", 3 => "Custom", _ => "Unknown"
            };
            ModeText.Text = $"{ResourceHelper.GetString("Dashboard" + profile)}  ·  {ResourceHelper.GetString("Dashboard" + fan)}";
        });
    }

    private void LoadSystemDeviceData()
    {
        try
        {
            string systemModel = Helpers.ResourceHelper.GetString("HomePage_UnknownSystem");

            using (RegistryKey? key = Registry.LocalMachine.OpenSubKey(@"HARDWARE\DESCRIPTION\System\BIOS"))
            {
                if (key != null)
                {
                    object? prodName = key.GetValue("SystemProductName");
                    if (prodName != null)
                    {
                        systemModel = prodName.ToString() ?? systemModel;
                    }
                }
            }

            BoardNumberText.Text = string.Format(Helpers.ResourceHelper.GetString("HomePage_SystemModel"), systemModel);

            if (systemModel.IndexOf("Victus", StringComparison.OrdinalIgnoreCase) >= 0)
            {
                DeviceTitleText.Text = "HP Victus";
                DeviceImage.Source = new BitmapImage(new Uri("ms-appx:///icons/hpvictus.png"));
            }
            else if (systemModel.IndexOf("Omen", StringComparison.OrdinalIgnoreCase) >= 0)
            {
                DeviceTitleText.Text = "HP OMEN";
                DeviceImage.Source = new BitmapImage(new Uri("ms-appx:///icons/hpomen.png"));
            }
            else
            {
                DeviceTitleText.Text = systemModel;
                BoardNumberText.Visibility = Visibility.Collapsed;
                DeviceImage.Visibility = Visibility.Collapsed;
            }
        }
        catch (Exception)
        {
            DeviceTitleText.Text = ResourceHelper.GetString("HomePage_UnknownSystem");
            BoardNumberText.Text = Helpers.ResourceHelper.GetString("HomePage_SystemModelError");
        }
    }

    private static MainWindow? Shell => ((App)Application.Current).GetMainWindow() as MainWindow;

    private void Cooling_Click(object sender, RoutedEventArgs args) =>
        Shell?.NavigateToPerformance(null);

    private void Lighting_Click(object sender, RoutedEventArgs args) =>
        Shell?.NavigateToLighting();
}
