using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using OmenSpace_App.Pages;

// To learn more about WinUI, the WinUI project structure,
// and more about our project templates, see: http://aka.ms/winui-project-info.

namespace OmenSpace_App;

public sealed partial class MainWindow : Window
{
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    private static extern uint GetDpiForWindow(IntPtr hwnd);

    public MainWindow(string? initialPage = null)
    {
        try
        {
            this.InitializeComponent();

            ExtendsContentIntoTitleBar = true;
            SetTitleBar(AppTitleBar);

            AppWindow.SetIcon(System.IO.Path.Combine(AppContext.BaseDirectory, "icons", "omen-space.ico"));

            IntPtr hWnd = WinRT.Interop.WindowNative.GetWindowHandle(this);
            double dpiScale = GetDpiForWindow(hWnd) / 96.0;

            int width = (int)(1080 * dpiScale);
            int height = (int)(720 * dpiScale);

            var displayArea = DisplayArea.GetFromWindowId(AppWindow.Id, DisplayAreaFallback.Primary);
            var workArea = displayArea.WorkArea;
            width = Math.Min(width, workArea.Width);
            height = Math.Min(height, workArea.Height);
            AppWindow.Resize(new Windows.Graphics.SizeInt32(width, height));
            int x = workArea.X + (workArea.Width - width) / 2;
            int y = workArea.Y + (workArea.Height - height) / 2;
            AppWindow.Move(new Windows.Graphics.PointInt32(x, y));

            NavView.SelectedItem = NavView.MenuItems[0];
            if (NavFrame.Content == null)
                NavFrame.Navigate(typeof(HomePage));

            if (App.IpcClient != null)
            {
                App.IpcClient.Connected += (s, e) => DispatcherQueue.TryEnqueue(() => BackendConnectionInfoBar.IsOpen = false);
                App.IpcClient.Disconnected += (s, e) => DispatcherQueue.TryEnqueue(() => BackendConnectionInfoBar.IsOpen = true);
            }

            this.SizeChanged += MainWindow_SizeChanged;

            if (Helpers.LocalSettings.Values.TryGetValue("AppTheme", out object? themeObj))
            {
                string theme = themeObj?.ToString() ?? "";
                if (this.Content is FrameworkElement rootElement)
                {
                    if (theme == "Light") rootElement.RequestedTheme = ElementTheme.Light;
                    else if (theme == "Dark") rootElement.RequestedTheme = ElementTheme.Dark;
                    else rootElement.RequestedTheme = ElementTheme.Default;
                }
            }
        }
        catch (System.Exception ex)
        {
            OmenSpace.Core.Services.Logger.LogInfo("MainWindow Crash:\n" + ex.ToString());
            throw;
        }
    }

    private void MainWindow_SizeChanged(object sender, WindowSizeChangedEventArgs args)
    {
        IntPtr hWnd = WinRT.Interop.WindowNative.GetWindowHandle(this);
        double dpiScale = GetDpiForWindow(hWnd) / 96.0;
        int minWidth = (int)(800 * dpiScale);
        int minHeight = (int)(550 * dpiScale);

        if (AppWindow.Size.Width < minWidth || AppWindow.Size.Height < minHeight)
        {
            int newWidth = Math.Max(AppWindow.Size.Width, minWidth);
            int newHeight = Math.Max(AppWindow.Size.Height, minHeight);
            AppWindow.Resize(new Windows.Graphics.SizeInt32(newWidth, newHeight));
        }
    }

    private void TitleBar_PaneToggleRequested(TitleBar sender, object args)
    {
        NavView.IsPaneOpen = !NavView.IsPaneOpen;
    }

    private void TitleBar_BackRequested(TitleBar sender, object args)
    {
        NavFrame.GoBack();
    }

    private void NavView_SelectionChanged(NavigationView sender, NavigationViewSelectionChangedEventArgs args)
    {
        if (args.IsSettingsSelected)
        {
            NavFrame.Navigate(typeof(SettingsPage));
        }
        else if (args.SelectedItem is NavigationViewItem item)
        {
            switch (item.Tag)
            {
                case "home":
                    NavFrame.Navigate(typeof(HomePage));
                    break;
                case "performance":
                    NavFrame.Navigate(typeof(PerformancePage), _performanceParameter);
                    _performanceParameter = null;
                    break;
                case "gpu_mode":
                    NavFrame.Navigate(typeof(GpuModePage));
                    break;
                case "lighting":
                    NavFrame.Navigate(typeof(LightingPage));
                    break;
                case "settings":
                    NavFrame.Navigate(typeof(SettingsPage));
                    break;
            }
        }
    }

    private string? _performanceParameter;

    public void NavigateToPerformance(string? parameter)
    {
        foreach (var item in NavView.MenuItems)
        {
            if (item is NavigationViewItem navItem && navItem.Tag?.ToString() == "performance")
            {
                if (ReferenceEquals(NavView.SelectedItem, navItem))
                {
                    if (parameter != null) NavFrame.Navigate(typeof(PerformancePage), parameter);
                    return;
                }
                _performanceParameter = parameter;
                NavView.SelectedItem = navItem;
                break;
            }
        }
    }

    public void NavigateToLighting()
    {
        foreach (var item in NavView.MenuItems)
        {
            if (item is NavigationViewItem navItem && navItem.Tag?.ToString() == "lighting")
            {
                NavView.SelectedItem = navItem;
                break;
            }
        }
    }
}
