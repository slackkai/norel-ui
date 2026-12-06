<#
.SYNOPSIS
    Launches a Windows GUI app, captures an exact full-window PNG screenshot,
    and cleanly closes the app with exit/orphan verification.

.DESCRIPTION
    Enables Per-Monitor DPI Awareness v2 so coordinates and pixels are never
    cropped or scaled on HiDPI displays. Launches the target app, waits until
    its main window is visible plus -WaitSeconds for GPU/Direct3D rendering to
    settle, raises it to the foreground, captures the exact visible full window
    via PrintWindow(PW_RENDERFULLCONTENT = 2) cropped to DWMWA_EXTENDED_FRAME_BOUNDS,
    and automatically validates interior pixels — falling back to CopyFromScreen
    on DWMWA_EXTENDED_FRAME_BOUNDS if PrintWindow fails or yields a blank/black
    D3D surface. Saves a 100% opaque 24bpp PNG and closes the window cleanly.

.PARAMETER ExePath
    Path to the executable to launch (or command name on PATH). If omitted,
    auto-discovers <cargo target_directory>/release/norel-studio.exe.

.PARAMETER Args
    Optional command-line arguments passed verbatim to the executable.

.PARAMETER OutPath
    Destination path for the captured PNG screenshot.

.PARAMETER WaitSeconds
    Seconds to wait after the main window becomes visible before capturing (default: 3).

.PARAMETER StartupTimeoutSeconds
    Maximum seconds to wait for the main window to appear (default: 30).

.PARAMETER PreferScreenCapture
    Optional switch to use DWMWA_EXTENDED_FRAME_BOUNDS + CopyFromScreen directly.

.EXAMPLE
    pwsh -NoLogo -NoProfile -File tools/capture_window.ps1 `
        -Args @("--preset", "precision", "--theme", "dark") `
        -OutPath "studio_precision_dark.png" `
        -WaitSeconds 3

.EXAMPLE
    pwsh -NoLogo -NoProfile -File tools/capture_window.ps1 `
        -ExePath "target\release\norel-studio.exe" `
        -Args @("--page", "settings", "--preset", "tonal", "--theme", "dark") `
        -OutPath "docs\assets\studio-settings-tonal.png" `
        -WaitSeconds 3
#>

[CmdletBinding()]
param(
    [string]$ExePath = "",

    [Alias("ArgumentList")]
    [string[]]$Args = @(),

    [Parameter(Mandatory = $true)]
    [string]$OutPath,

    [ValidateRange(0, 120)]
    [int]$WaitSeconds = 3,

    [ValidateRange(1, 120)]
    [int]$StartupTimeoutSeconds = 30,

    [switch]$PreferScreenCapture
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

Add-Type -AssemblyName System.Drawing

if (-not ("NorelTools.Capture.Win32" -as [type])) {
    $seenRefs = New-Object System.Collections.Generic.HashSet[string]
    $drawingRefs = New-Object System.Collections.Generic.List[string]
    foreach ($baseAsm in @([System.Drawing.Bitmap].Assembly, [System.Drawing.Rectangle].Assembly)) {
        if (-not [string]::IsNullOrEmpty($baseAsm.Location) -and $seenRefs.Add($baseAsm.Location)) {
            $drawingRefs.Add($baseAsm.Location)
        }
        foreach ($refName in $baseAsm.GetReferencedAssemblies()) {
            try {
                $loaded = [System.Reflection.Assembly]::Load($refName)
                if (-not [string]::IsNullOrEmpty($loaded.Location) -and $seenRefs.Add($loaded.Location)) {
                    $drawingRefs.Add($loaded.Location)
                }
            } catch { }
        }
    }
    foreach ($extraRef in @("System.Collections", "System.Runtime.InteropServices", "System.Threading.Thread")) {
        if ($seenRefs.Add($extraRef)) { $drawingRefs.Add($extraRef) }
    }
    Add-Type -ReferencedAssemblies $drawingRefs.ToArray() -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

namespace NorelTools.Capture
{
    public struct BitmapStats
    {
        public int Width;
        public int Height;
        public double InteriorNonBlackPct;
        public int InteriorUniqueColors;
        public int FullUniqueColors;
        public bool LooksBlankOrBlack;
    }

    public struct CaptureOutcome
    {
        public bool Success;
        public string Method;
        public int Width;
        public int Height;
        public double InteriorNonBlackPct;
        public int InteriorUniqueColors;
        public bool UsedFallback;
        public string Notes;
    }

    public struct ProcEntry
    {
        public int Pid;
        public int ParentPid;
        public string Name;
        public long CreateTimeTicks;
    }

    public static class Win32
    {
        private const uint WM_CLOSE = 0x0010;
        private const uint GW_OWNER = 4;
        private const int GWL_EXSTYLE = -20;
        private const long WS_EX_TRANSPARENT = 0x00000020L;
        private const long WS_EX_TOOLWINDOW = 0x00000080L;
        private const long WS_EX_NOACTIVATE = 0x08000000L;
        private const int SW_RESTORE = 9;
        private const int DWMWA_EXTENDED_FRAME_BOUNDS = 9;
        private const int DWMWA_CLOAKED = 14;
        private const uint PW_RENDERFULLCONTENT = 0x00000002;
        private const uint SWP_NOSIZE = 0x0001;
        private const uint SWP_NOMOVE = 0x0002;
        private const uint SWP_NOZORDER = 0x0004;
        private const uint SWP_NOACTIVATE = 0x0010;
        private const uint SWP_SHOWWINDOW = 0x0040;
        private const uint MONITOR_DEFAULTTONEAREST = 0x00000002;
        private const uint TH32CS_SNAPPROCESS = 0x00000002;
        private const uint PROCESS_QUERY_LIMITED_INFORMATION = 0x1000;

        private static readonly IntPtr HWND_TOPMOST = new IntPtr(-1);
        private static readonly IntPtr HWND_NOTOPMOST = new IntPtr(-2);

        [StructLayout(LayoutKind.Sequential)]
        public struct RECT
        {
            public int Left;
            public int Top;
            public int Right;
            public int Bottom;
            public int Width { get { return Right - Left; } }
            public int Height { get { return Bottom - Top; } }
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct MONITORINFO
        {
            public int cbSize;
            public RECT rcMonitor;
            public RECT rcWork;
            public uint dwFlags;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct FILETIME
        {
            public uint dwLowDateTime;
            public uint dwHighDateTime;
        }

        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
        private struct PROCESSENTRY32W
        {
            public uint dwSize;
            public uint cntUsage;
            public uint th32ProcessID;
            public IntPtr th32DefaultHeapID;
            public uint th32ModuleID;
            public uint cntThreads;
            public uint th32ParentProcessID;
            public int pcPriClassBase;
            public uint dwFlags;
            [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 260)]
            public string szExeFile;
        }

        private delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);

        [DllImport("user32.dll")]
        private static extern IntPtr SetProcessDpiAwarenessContext(IntPtr value);

        [DllImport("user32.dll")]
        private static extern bool EnumWindows(EnumWindowsProc lpEnumFunc, IntPtr lParam);

        [DllImport("user32.dll")]
        private static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool IsWindowVisible(IntPtr hWnd);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool IsIconic(IntPtr hWnd);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);

        [DllImport("user32.dll")]
        private static extern IntPtr GetWindow(IntPtr hWnd, uint uCmd);

        [DllImport("user32.dll", EntryPoint = "GetWindowLongPtrW")]
        private static extern IntPtr GetWindowLongPtr64(IntPtr hWnd, int nIndex);

        [DllImport("user32.dll", EntryPoint = "GetWindowLongW")]
        private static extern int GetWindowLong32(IntPtr hWnd, int nIndex);

        [DllImport("user32.dll", CharSet = CharSet.Unicode)]
        private static extern int GetWindowTextLengthW(IntPtr hWnd);

        [DllImport("user32.dll", CharSet = CharSet.Unicode)]
        private static extern int GetClassNameW(IntPtr hWnd, StringBuilder lpClassName, int nMaxCount);

        [DllImport("user32.dll")]
        private static extern IntPtr GetForegroundWindow();

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool SetForegroundWindow(IntPtr hWnd);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool BringWindowToTop(IntPtr hWnd);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool AllowSetForegroundWindow(int dwProcessId);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool AttachThreadInput(uint idAttach, uint idAttachTo, bool fAttach);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool SetWindowPos(
            IntPtr hWnd, IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);

        [DllImport("user32.dll")]
        private static extern IntPtr MonitorFromWindow(IntPtr hwnd, uint dwFlags);

        [DllImport("user32.dll", CharSet = CharSet.Unicode)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetMonitorInfoW(IntPtr hMonitor, ref MONITORINFO lpmi);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool PrintWindow(IntPtr hwnd, IntPtr hdcBlt, uint nFlags);

        [DllImport("user32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool PostMessageW(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);

        [DllImport("dwmapi.dll")]
        private static extern int DwmGetWindowAttribute(IntPtr hwnd, int dwAttribute, out int pvAttribute, int cbAttribute);

        [DllImport("dwmapi.dll")]
        private static extern int DwmGetWindowAttribute(IntPtr hwnd, int dwAttribute, out RECT pvAttribute, int cbAttribute);

        [DllImport("dwmapi.dll")]
        private static extern int DwmFlush();

        [DllImport("kernel32.dll")]
        private static extern uint GetCurrentThreadId();

        [DllImport("kernel32.dll", SetLastError = true)]
        private static extern IntPtr OpenProcess(uint dwDesiredAccess, bool bInheritHandle, int dwProcessId);

        [DllImport("kernel32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool CloseHandle(IntPtr hObject);

        [DllImport("kernel32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetProcessTimes(
            IntPtr hProcess,
            out FILETIME lpCreationTime,
            out FILETIME lpExitTime,
            out FILETIME lpKernelTime,
            out FILETIME lpUserTime);

        [DllImport("kernel32.dll", SetLastError = true)]
        private static extern IntPtr CreateToolhelp32Snapshot(uint dwFlags, uint th32ProcessID);

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool Process32FirstW(IntPtr hSnapshot, ref PROCESSENTRY32W lppe);

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool Process32NextW(IntPtr hSnapshot, ref PROCESSENTRY32W lppe);

        public static void EnablePerMonitorDpiV2()
        {
            try { SetProcessDpiAwarenessContext(new IntPtr(-4)); } catch { }
        }

        private static long GetExStyle(IntPtr hWnd)
        {
            if (IntPtr.Size == 8) return GetWindowLongPtr64(hWnd, GWL_EXSTYLE).ToInt64();
            return GetWindowLong32(hWnd, GWL_EXSTYLE);
        }

        private static bool IsCloaked(IntPtr hWnd)
        {
            int cloaked = 0;
            int hr = DwmGetWindowAttribute(hWnd, DWMWA_CLOAKED, out cloaked, Marshal.SizeOf<int>());
            return hr == 0 && cloaked != 0;
        }

        private static bool IsSystemOverlayClass(IntPtr hWnd)
        {
            var sb = new StringBuilder(128);
            int n = GetClassNameW(hWnd, sb, sb.Capacity);
            if (n <= 0) return false;
            string cls = sb.ToString();
            return cls.StartsWith("UAC_InputIndicator", StringComparison.OrdinalIgnoreCase)
                || cls.StartsWith("UAC Input Indicator", StringComparison.OrdinalIgnoreCase)
                || cls.Equals("IME", StringComparison.OrdinalIgnoreCase)
                || cls.Equals("MSCTFIME UI", StringComparison.OrdinalIgnoreCase)
                || cls.Equals("CiceroUIWndFrame", StringComparison.OrdinalIgnoreCase)
                || cls.Equals("CicLoaderWndClass", StringComparison.OrdinalIgnoreCase)
                || cls.Equals("tooltips_class32", StringComparison.OrdinalIgnoreCase)
                || cls.Equals("Touch Tooltip Window", StringComparison.OrdinalIgnoreCase)
                || cls.Equals("ComboLBox", StringComparison.OrdinalIgnoreCase);
        }

        public static bool IsUsableVisibleWindow(IntPtr hWnd, int minDim)
        {
            if (hWnd == IntPtr.Zero) return false;
            if (!IsWindowVisible(hWnd) || IsIconic(hWnd)) return false;
            if (IsCloaked(hWnd)) return false;
            long ex = GetExStyle(hWnd);
            if ((ex & WS_EX_NOACTIVATE) != 0) return false;
            if ((ex & WS_EX_TRANSPARENT) != 0) return false;
            if (IsSystemOverlayClass(hWnd)) return false;
            RECT r;
            if (!GetWindowRect(hWnd, out r)) return false;
            return r.Width >= minDim && r.Height >= minDim;
        }

        public static IntPtr FindVisibleMainWindowForPids(int[] pids, IntPtr mainHandleHint)
        {
            if (pids == null || pids.Length == 0) return IntPtr.Zero;

            var pidSet = new HashSet<int>(pids);
            IntPtr best = IntPtr.Zero;
            long bestScore = long.MinValue;

            Action<IntPtr> consider = (hWnd) =>
            {
                if (!IsUsableVisibleWindow(hWnd, 64)) return;
                RECT r;
                if (!GetWindowRect(hWnd, out r)) return;
                long area = (long)r.Width * (long)r.Height;
                bool isOwned = GetWindow(hWnd, GW_OWNER) != IntPtr.Zero;
                bool isTool = (GetExStyle(hWnd) & WS_EX_TOOLWINDOW) != 0;
                bool hasTitle = GetWindowTextLengthW(hWnd) > 0;

                long score = area;
                if (!isOwned) score += 1000000000L;
                if (!isTool) score += 500000000L;
                if (hasTitle) score += 100000000L;

                if (score > bestScore)
                {
                    bestScore = score;
                    best = hWnd;
                }
            };

            if (mainHandleHint != IntPtr.Zero)
            {
                uint hintPid;
                GetWindowThreadProcessId(mainHandleHint, out hintPid);
                if (pidSet.Contains((int)hintPid))
                {
                    consider(mainHandleHint);
                }
            }

            EnumWindows((hWnd, lParam) =>
            {
                uint winPid;
                GetWindowThreadProcessId(hWnd, out winPid);
                if (!pidSet.Contains((int)winPid)) return true;
                consider(hWnd);
                return true;
            }, IntPtr.Zero);

            return best;
        }

        public static int GetWindowPid(IntPtr hWnd)
        {
            if (hWnd == IntPtr.Zero) return 0;
            uint pid;
            GetWindowThreadProcessId(hWnd, out pid);
            return (int)pid;
        }

        public static RECT GetExtendedBounds(IntPtr hWnd)
        {
            RECT ext;
            int hr = DwmGetWindowAttribute(hWnd, DWMWA_EXTENDED_FRAME_BOUNDS, out ext, Marshal.SizeOf<RECT>());
            if (hr == 0 && ext.Width > 0 && ext.Height > 0)
            {
                return ext;
            }
            RECT wr;
            GetWindowRect(hWnd, out wr);
            return wr;
        }

        public static void EnsureWindowOnMonitor(IntPtr hWnd)
        {
            RECT wr;
            if (!GetWindowRect(hWnd, out wr)) return;
            IntPtr hMon = MonitorFromWindow(hWnd, MONITOR_DEFAULTTONEAREST);
            if (hMon == IntPtr.Zero) return;

            var mi = new MONITORINFO { cbSize = Marshal.SizeOf<MONITORINFO>() };
            if (!GetMonitorInfoW(hMon, ref mi)) return;

            RECT work = mi.rcWork;
            int newLeft = wr.Left;
            int newTop = wr.Top;

            if (wr.Width <= work.Width)
            {
                if (newLeft < work.Left) newLeft = work.Left;
                if (newLeft + wr.Width > work.Right) newLeft = work.Right - wr.Width;
            }
            if (wr.Height <= work.Height)
            {
                if (newTop < work.Top) newTop = work.Top;
                if (newTop + wr.Height > work.Bottom) newTop = work.Bottom - wr.Height;
            }

            if (newLeft != wr.Left || newTop != wr.Top)
            {
                SetWindowPos(hWnd, IntPtr.Zero, newLeft, newTop, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_SHOWWINDOW);
                try { DwmFlush(); } catch { }
            }
        }

        public static void BringToForeground(IntPtr hWnd, int targetPid)
        {
            if (hWnd == IntPtr.Zero) return;
            if (IsIconic(hWnd))
            {
                ShowWindow(hWnd, SW_RESTORE);
            }

            EnsureWindowOnMonitor(hWnd);
            AllowSetForegroundWindow(targetPid);

            // Raise cleanly above normal windows even when foreground lock is active
            SetWindowPos(hWnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
            SetWindowPos(hWnd, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);

            IntPtr fg = GetForegroundWindow();
            uint fgPid;
            uint fgThread = fg != IntPtr.Zero ? GetWindowThreadProcessId(fg, out fgPid) : 0;
            uint curThread = GetCurrentThreadId();
            uint tgtPid;
            uint tgtThread = GetWindowThreadProcessId(hWnd, out tgtPid);

            bool attachedFg = false;
            bool attachedTgt = false;
            try
            {
                if (fgThread != 0 && fgThread != curThread)
                {
                    attachedFg = AttachThreadInput(curThread, fgThread, true);
                }
                if (tgtThread != 0 && tgtThread != curThread)
                {
                    attachedTgt = AttachThreadInput(curThread, tgtThread, true);
                }
                BringWindowToTop(hWnd);
                SetForegroundWindow(hWnd);
            }
            finally
            {
                if (attachedTgt) AttachThreadInput(curThread, tgtThread, false);
                if (attachedFg) AttachThreadInput(curThread, fgThread, false);
            }

            try { DwmFlush(); } catch { }
        }

        private static Bitmap CropToOpaque24bpp(Bitmap src, Rectangle crop)
        {
            int x = Math.Max(0, Math.Min(crop.X, src.Width - 1));
            int y = Math.Max(0, Math.Min(crop.Y, src.Height - 1));
            int w = Math.Max(1, Math.Min(crop.Width, src.Width - x));
            int h = Math.Max(1, Math.Min(crop.Height, src.Height - y));

            var dst = new Bitmap(w, h, PixelFormat.Format24bppRgb);
            using (var g = Graphics.FromImage(dst))
            {
                g.CompositingMode = CompositingMode.SourceCopy;
                g.InterpolationMode = InterpolationMode.NearestNeighbor;
                g.DrawImage(src, new Rectangle(0, 0, w, h), new Rectangle(x, y, w, h), GraphicsUnit.Pixel);
            }
            return dst;
        }

        private static BitmapStats AnalyzeBitmap24(Bitmap bmp)
        {
            var stats = new BitmapStats
            {
                Width = bmp.Width,
                Height = bmp.Height,
                InteriorNonBlackPct = 0.0,
                InteriorUniqueColors = 0,
                FullUniqueColors = 0,
                LooksBlankOrBlack = true
            };

            if (bmp.Width <= 0 || bmp.Height <= 0) return stats;

            var rect = new Rectangle(0, 0, bmp.Width, bmp.Height);
            BitmapData bd = bmp.LockBits(rect, ImageLockMode.ReadOnly, PixelFormat.Format24bppRgb);
            try
            {
                int stride = bd.Stride;
                int bytesLen = Math.Abs(stride) * bmp.Height;
                byte[] buf = new byte[bytesLen];
                Marshal.Copy(bd.Scan0, buf, 0, bytesLen);

                // Inspect interior [15%..85%] x [15%..85%] to ignore titlebar/border chrome
                // and reliably detect a black D3D client surface.
                int x0 = (int)(bmp.Width * 0.15);
                int x1 = Math.Max(x0 + 1, (int)(bmp.Width * 0.85));
                int y0 = (int)(bmp.Height * 0.15);
                int y1 = Math.Max(y0 + 1, (int)(bmp.Height * 0.85));

                int stepX = Math.Max(1, (x1 - x0) / 48);
                int stepY = Math.Max(1, (y1 - y0) / 36);

                int total = 0;
                int nonBlack = 0;
                var uniqueInterior = new HashSet<int>();

                for (int y = y0; y < y1; y += stepY)
                {
                    int rowOffset = y * stride;
                    for (int x = x0; x < x1; x += stepX)
                    {
                        int idx = rowOffset + x * 3;
                        byte b = buf[idx];
                        byte g = buf[idx + 1];
                        byte r = buf[idx + 2];
                        total++;
                        if (r > 4 || g > 4 || b > 4)
                        {
                            nonBlack++;
                        }
                        int q = ((r >> 3) << 10) | ((g >> 3) << 5) | (b >> 3);
                        uniqueInterior.Add(q);
                    }
                }

                // Also inspect full frame [2%..98%] so solid-background apps with real chrome
                // (e.g. an empty text editor) are not misclassified as blank.
                int fx0 = Math.Max(0, (int)(bmp.Width * 0.02));
                int fx1 = Math.Max(fx0 + 1, (int)(bmp.Width * 0.98));
                int fy0 = Math.Max(0, (int)(bmp.Height * 0.02));
                int fy1 = Math.Max(fy0 + 1, (int)(bmp.Height * 0.98));
                int fStepX = Math.Max(1, (fx1 - fx0) / 64);
                int fStepY = Math.Max(1, (fy1 - fy0) / 48);
                var uniqueFull = new HashSet<int>();
                for (int y = fy0; y < fy1; y += fStepY)
                {
                    int rowOffset = y * stride;
                    for (int x = fx0; x < fx1; x += fStepX)
                    {
                        int idx = rowOffset + x * 3;
                        byte b = buf[idx];
                        byte g = buf[idx + 1];
                        byte r = buf[idx + 2];
                        int q = ((r >> 3) << 10) | ((g >> 3) << 5) | (b >> 3);
                        uniqueFull.Add(q);
                    }
                }

                stats.InteriorNonBlackPct = total > 0 ? Math.Round((nonBlack * 100.0) / total, 2) : 0.0;
                stats.InteriorUniqueColors = uniqueInterior.Count;
                stats.FullUniqueColors = uniqueFull.Count;
                stats.LooksBlankOrBlack = (stats.InteriorNonBlackPct < 2.0) || (stats.FullUniqueColors < 3);
            }
            finally
            {
                bmp.UnlockBits(bd);
            }

            return stats;
        }

        private static Bitmap TryCapturePrintWindow(IntPtr hWnd, out bool ok)
        {
            ok = false;
            RECT wr;
            if (!GetWindowRect(hWnd, out wr) || wr.Width <= 0 || wr.Height <= 0)
            {
                return null;
            }
            RECT ext = GetExtendedBounds(hWnd);

            // Use Format32bppRgb (BGRX) so alpha bytes written as 0 by GDI/DWM never hide RGB content.
            using (var raw = new Bitmap(wr.Width, wr.Height, PixelFormat.Format32bppRgb))
            {
                using (var g = Graphics.FromImage(raw))
                {
                    g.Clear(Color.Black);
                    IntPtr hdc = g.GetHdc();
                    try
                    {
                        ok = PrintWindow(hWnd, hdc, PW_RENDERFULLCONTENT);
                    }
                    finally
                    {
                        g.ReleaseHdc(hdc);
                    }
                }

                if (!ok) return null;

                var crop = new Rectangle(
                    ext.Left - wr.Left,
                    ext.Top - wr.Top,
                    ext.Width > 0 ? ext.Width : wr.Width,
                    ext.Height > 0 ? ext.Height : wr.Height);

                return CropToOpaque24bpp(raw, crop);
            }
        }

        private static Bitmap CaptureCopyFromScreen(IntPtr hWnd, int targetPid, out string errorMsg)
        {
            errorMsg = "";
            EnsureWindowOnMonitor(hWnd);
            SetWindowPos(hWnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
            AllowSetForegroundWindow(targetPid);
            SetForegroundWindow(hWnd);

            try { DwmFlush(); } catch { }
            Thread.Sleep(250);
            try { DwmFlush(); } catch { }

            try
            {
                RECT ext = GetExtendedBounds(hWnd);
                if (ext.Width <= 0 || ext.Height <= 0)
                {
                    errorMsg = "Invalid extended window bounds.";
                    return null;
                }

                var bmp = new Bitmap(ext.Width, ext.Height, PixelFormat.Format24bppRgb);
                try
                {
                    using (var g = Graphics.FromImage(bmp))
                    {
                        g.CopyFromScreen(ext.Left, ext.Top, 0, 0, new Size(ext.Width, ext.Height), CopyPixelOperation.SourceCopy);
                    }
                    return bmp;
                }
                catch (Exception ex)
                {
                    bmp.Dispose();
                    errorMsg = ex.Message;
                    return null;
                }
            }
            finally
            {
                SetWindowPos(hWnd, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }

        public static CaptureOutcome CaptureWindowToPng(IntPtr hWnd, int targetPid, string outPath, bool preferScreen)
        {
            var outcome = new CaptureOutcome { Success = false, Method = "", Notes = "" };

            Bitmap printBmp = null;
            Bitmap screenBmp = null;
            Bitmap chosen = null;

            try
            {
                BitmapStats printStats = new BitmapStats { LooksBlankOrBlack = true };
                bool printOk = false;

                if (!preferScreen)
                {
                    printBmp = TryCapturePrintWindow(hWnd, out printOk);
                    if (printOk && printBmp != null)
                    {
                        printStats = AnalyzeBitmap24(printBmp);
                    }
                }

                if (!preferScreen && printOk && printBmp != null && !printStats.LooksBlankOrBlack)
                {
                    chosen = printBmp;
                    outcome.Method = "PrintWindow(PW_RENDERFULLCONTENT)";
                    outcome.Width = printStats.Width;
                    outcome.Height = printStats.Height;
                    outcome.InteriorNonBlackPct = printStats.InteriorNonBlackPct;
                    outcome.InteriorUniqueColors = printStats.InteriorUniqueColors;
                    outcome.UsedFallback = false;
                    outcome.Notes = string.Format(
                        "PrintWindow captured non-blank content cropped to DWMWA_EXTENDED_FRAME_BOUNDS (fullUniqueColors={0}).",
                        printStats.FullUniqueColors);
                }
                else
                {
                    string screenErr;
                    screenBmp = CaptureCopyFromScreen(hWnd, targetPid, out screenErr);
                    if (screenBmp != null)
                    {
                        BitmapStats screenStats = AnalyzeBitmap24(screenBmp);
                        bool screenBetter = (printBmp == null)
                            || preferScreen
                            || (screenStats.FullUniqueColors > printStats.FullUniqueColors)
                            || (screenStats.InteriorUniqueColors > printStats.InteriorUniqueColors)
                            || (screenStats.InteriorNonBlackPct > printStats.InteriorNonBlackPct + 5.0);

                        if (screenBetter)
                        {
                            chosen = screenBmp;
                            outcome.Method = "CopyFromScreen(DWMWA_EXTENDED_FRAME_BOUNDS)";
                            outcome.Width = screenStats.Width;
                            outcome.Height = screenStats.Height;
                            outcome.InteriorNonBlackPct = screenStats.InteriorNonBlackPct;
                            outcome.InteriorUniqueColors = screenStats.InteriorUniqueColors;
                            outcome.UsedFallback = !preferScreen;
                            outcome.Notes = preferScreen
                                ? "Used CopyFromScreen directly as requested."
                                : string.Format(
                                    "Fallback triggered (PrintWindow ok={0}, nonBlack={1}%, fullUniqueColors={2}).",
                                    printOk, printStats.InteriorNonBlackPct, printStats.FullUniqueColors);
                        }
                        else if (printBmp != null)
                        {
                            chosen = printBmp;
                            outcome.Method = "PrintWindow(PW_RENDERFULLCONTENT)";
                            outcome.Width = printStats.Width;
                            outcome.Height = printStats.Height;
                            outcome.InteriorNonBlackPct = printStats.InteriorNonBlackPct;
                            outcome.InteriorUniqueColors = printStats.InteriorUniqueColors;
                            outcome.UsedFallback = false;
                            outcome.Notes = "Kept PrintWindow result after checking CopyFromScreen.";
                        }
                    }
                    else if (printBmp != null)
                    {
                        chosen = printBmp;
                        outcome.Method = "PrintWindow(PW_RENDERFULLCONTENT)";
                        outcome.Width = printStats.Width;
                        outcome.Height = printStats.Height;
                        outcome.InteriorNonBlackPct = printStats.InteriorNonBlackPct;
                        outcome.InteriorUniqueColors = printStats.InteriorUniqueColors;
                        outcome.UsedFallback = false;
                        outcome.Notes = string.Format(
                            "CopyFromScreen unavailable ({0}); kept PrintWindow output (fullUniqueColors={1}).",
                            screenErr, printStats.FullUniqueColors);
                    }
                    else
                    {
                        outcome.Notes = string.Format(
                            "PrintWindow failed (ok={0}) and CopyFromScreen failed ({1}).",
                            printOk, screenErr);
                    }
                }

                if (chosen == null)
                {
                    outcome.Success = false;
                    if (string.IsNullOrEmpty(outcome.Notes))
                    {
                        outcome.Notes = "Both PrintWindow and CopyFromScreen failed to capture window.";
                    }
                    return outcome;
                }

                chosen.Save(outPath, ImageFormat.Png);
                outcome.Success = true;
                return outcome;
            }
            finally
            {
                if (printBmp != null) printBmp.Dispose();
                if (screenBmp != null) screenBmp.Dispose();
            }
        }

        public static bool SendClose(IntPtr hWnd)
        {
            if (hWnd == IntPtr.Zero) return false;
            return PostMessageW(hWnd, WM_CLOSE, IntPtr.Zero, IntPtr.Zero);
        }

        public static long GetProcessCreateTimeTicks(int pid)
        {
            IntPtr h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
            if (h == IntPtr.Zero) return 0;
            try
            {
                FILETIME create, exit, kernel, user;
                if (!GetProcessTimes(h, out create, out exit, out kernel, out user)) return 0;
                return ((long)create.dwHighDateTime << 32) | create.dwLowDateTime;
            }
            finally
            {
                CloseHandle(h);
            }
        }

        public static List<ProcEntry> SnapshotProcesses()
        {
            var list = new List<ProcEntry>(256);
            IntPtr snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if (snap == IntPtr.Zero || snap == new IntPtr(-1)) return list;
            try
            {
                var entry = new PROCESSENTRY32W { dwSize = (uint)Marshal.SizeOf<PROCESSENTRY32W>() };
                if (Process32FirstW(snap, ref entry))
                {
                    do
                    {
                        int pid = (int)entry.th32ProcessID;
                        list.Add(new ProcEntry
                        {
                            Pid = pid,
                            ParentPid = (int)entry.th32ParentProcessID,
                            Name = entry.szExeFile ?? "",
                            CreateTimeTicks = GetProcessCreateTimeTicks(pid)
                        });
                    } while (Process32NextW(snap, ref entry));
                }
            }
            finally
            {
                CloseHandle(snap);
            }
            return list;
        }
    }
}
"@
}

[NorelTools.Capture.Win32]::EnablePerMonitorDpiV2()

$RepoRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot "..")).Path

function Get-CargoTargetDir {
    param([string]$RootDir)
    $fallback = Join-Path $RootDir "target"
    $manifest = Join-Path $RootDir "Cargo.toml"
    if (-not (Test-Path -LiteralPath $manifest -PathType Leaf)) { return $fallback }
    $prevNative = $PSNativeCommandUseErrorActionPreference
    $prevEap = $ErrorActionPreference
    try {
        $PSNativeCommandUseErrorActionPreference = $false
        $ErrorActionPreference = "Continue"
        $metaRaw = & cargo metadata --format-version 1 --no-deps --manifest-path $manifest 2>$null
        if ($LASTEXITCODE -eq 0 -and $null -ne $metaRaw) {
            $metaObj = ($metaRaw -join "`n") | ConvertFrom-Json
            if (-not [string]::IsNullOrWhiteSpace([string]$metaObj.target_directory)) {
                return [string]$metaObj.target_directory
            }
        }
    } catch { }
    finally {
        $PSNativeCommandUseErrorActionPreference = $prevNative
        $ErrorActionPreference = $prevEap
    }
    return $fallback
}

function Resolve-ExecutablePath {
    param([string]$PathOrName)
    if ([string]::IsNullOrWhiteSpace($PathOrName)) {
        $targetDir = Get-CargoTargetDir -RootDir $RepoRoot
        $candidates = @(
            (Join-Path $targetDir "release\norel-studio.exe"),
            (Join-Path $targetDir "release\norel-studio-gpui-fast.exe"),
            (Join-Path $targetDir "debug\norel-studio.exe")
        )
        foreach ($cand in $candidates) {
            if (Test-Path -LiteralPath $cand -PathType Leaf) {
                return (Resolve-Path -LiteralPath $cand).Path
            }
        }
        throw "No -ExePath provided and no built norel-studio.exe found under '$targetDir'. Run 'cargo build --release -p norel-studio' first or pass -ExePath."
    }
    if (Test-Path -LiteralPath $PathOrName -PathType Leaf) {
        return (Resolve-Path -LiteralPath $PathOrName).Path
    }
    $cmd = Get-Command -Name $PathOrName -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($null -ne $cmd -and (Test-Path -LiteralPath $cmd.Source -PathType Leaf)) {
        return $cmd.Source
    }
    throw "Executable not found: $PathOrName"
}

function Get-DescendantEntries {
    param(
        [int]$RootPid,
        [long]$RootCreateTime,
        [System.Collections.Generic.List[NorelTools.Capture.ProcEntry]]$Snapshot
    )
    $byParent = @{}
    foreach ($p in $Snapshot) {
        if (-not $byParent.ContainsKey($p.ParentPid)) {
            $byParent[$p.ParentPid] = New-Object System.Collections.Generic.List[NorelTools.Capture.ProcEntry]
        }
        $byParent[$p.ParentPid].Add($p)
    }

    $result = New-Object System.Collections.Generic.List[NorelTools.Capture.ProcEntry]
    $queue = New-Object System.Collections.Generic.Queue[int]
    $visited = New-Object System.Collections.Generic.HashSet[int]
    [void]$visited.Add($RootPid)
    $queue.Enqueue($RootPid)

    while ($queue.Count -gt 0) {
        $curr = $queue.Dequeue()
        if ($byParent.ContainsKey($curr)) {
            foreach ($child in $byParent[$curr]) {
                if ($visited.Add($child.Pid)) {
                    if ($RootCreateTime -eq 0 -or $child.CreateTimeTicks -eq 0 -or $child.CreateTimeTicks -ge $RootCreateTime) {
                        $result.Add($child)
                        $queue.Enqueue($child.Pid)
                    }
                }
            }
        }
    }
    return ,$result
}

$resolvedExe = Resolve-ExecutablePath -PathOrName $ExePath
$resolvedOut = [System.IO.Path]::GetFullPath($OutPath)
$outDir = [System.IO.Path]::GetDirectoryName($resolvedOut)
if (-not [string]::IsNullOrWhiteSpace($outDir) -and -not (Test-Path -LiteralPath $outDir)) {
    New-Item -ItemType Directory -Path $outDir -Force | Out-Null
}

$psi = [System.Diagnostics.ProcessStartInfo]::new()
$psi.FileName = $resolvedExe
$psi.UseShellExecute = $false
$psi.WorkingDirectory = (Get-Location).Path
foreach ($arg in $Args) {
    if ($null -ne $arg) {
        $psi.ArgumentList.Add($arg)
    }
}

$proc = [System.Diagnostics.Process]::new()
$proc.StartInfo = $psi

$targetPid = 0
$targetCreateTime = [int64]0
$windowOwnerPid = 0
$windowOwnerCreateTime = [int64]0
$hwnd = [IntPtr]::Zero
$trackedChildren = @{}
$outcome = $null
$cleanExit = $false
$exitTimeMs = -1.0
$exitCode = $null
$orphanCount = 0

function Test-PidAliveWithCreateTime {
    param(
        [int]$CheckPid,
        [long]$ExpectedCreateTime,
        [hashtable]$ProcessMap
    )
    if ($CheckPid -le 0 -or -not $ProcessMap.ContainsKey($CheckPid)) { return $false }
    $entry = $ProcessMap[$CheckPid]
    return ($ExpectedCreateTime -eq 0 -or $entry.CreateTimeTicks -eq 0 -or $entry.CreateTimeTicks -eq $ExpectedCreateTime)
}

try {
    $startupSw = [System.Diagnostics.Stopwatch]::StartNew()
    if (-not $proc.Start()) {
        throw "Failed to start process: $resolvedExe"
    }
    $targetPid = $proc.Id
    $targetCreateTime = [NorelTools.Capture.Win32]::GetProcessCreateTimeTicks($targetPid)

    # Wait for main window to appear (target PID first, plus live descendants for wrapper/AppX launchers)
    $timeoutMs = $StartupTimeoutSeconds * 1000
    $pollIter = 0
    while ($startupSw.ElapsedMilliseconds -lt $timeoutMs) {
        $pollIter++
        $proc.Refresh()
        $mainHint = if (-not $proc.HasExited) { $proc.MainWindowHandle } else { [IntPtr]::Zero }

        $found = [NorelTools.Capture.Win32]::FindVisibleMainWindowForPids([int[]]@($targetPid), $mainHint)
        if ($found -eq [IntPtr]::Zero -and (($pollIter % 4 -eq 0) -or $proc.HasExited)) {
            $snap = [NorelTools.Capture.Win32]::SnapshotProcesses()
            $desc = Get-DescendantEntries -RootPid $targetPid -RootCreateTime $targetCreateTime -Snapshot $snap
            foreach ($d in $desc) { $trackedChildren[$d.Pid] = $d }
            if ($desc.Count -gt 0) {
                $candidatePids = New-Object System.Collections.Generic.List[int]
                $candidatePids.Add($targetPid)
                foreach ($d in $desc) { $candidatePids.Add($d.Pid) }
                $found = [NorelTools.Capture.Win32]::FindVisibleMainWindowForPids($candidatePids.ToArray(), [IntPtr]::Zero)
            } elseif ($proc.HasExited) {
                throw "Process exited before creating a visible window (PID=$targetPid, ExitCode=$($proc.ExitCode))."
            }
        }

        if ($found -ne [IntPtr]::Zero) {
            $hwnd = $found
            $windowOwnerPid = [NorelTools.Capture.Win32]::GetWindowPid($hwnd)
            if ($windowOwnerPid -le 0) { $windowOwnerPid = $targetPid }
            $windowOwnerCreateTime = [NorelTools.Capture.Win32]::GetProcessCreateTimeTicks($windowOwnerPid)
            break
        }
        [System.Threading.Thread]::Sleep(15)
    }

    if ($hwnd -eq [IntPtr]::Zero) {
        throw "Timed out after ${StartupTimeoutSeconds}s waiting for visible window from PID=$targetPid ($resolvedExe)."
    }

    $collectLiveTree = {
        $snap = [NorelTools.Capture.Win32]::SnapshotProcesses()
        $map = @{}
        foreach ($p in $snap) { $map[$p.Pid] = $p }

        foreach ($d in (Get-DescendantEntries -RootPid $targetPid -RootCreateTime $targetCreateTime -Snapshot $snap)) {
            $trackedChildren[$d.Pid] = $d
        }
        if ($windowOwnerPid -ne $targetPid) {
            foreach ($d in (Get-DescendantEntries -RootPid $windowOwnerPid -RootCreateTime $windowOwnerCreateTime -Snapshot $snap)) {
                $trackedChildren[$d.Pid] = $d
            }
        }

        $livePids = New-Object System.Collections.Generic.List[int]
        $seen = New-Object System.Collections.Generic.HashSet[int]
        if (Test-PidAliveWithCreateTime -CheckPid $targetPid -ExpectedCreateTime $targetCreateTime -ProcessMap $map) {
            if ($seen.Add($targetPid)) { $livePids.Add($targetPid) }
        }
        if (Test-PidAliveWithCreateTime -CheckPid $windowOwnerPid -ExpectedCreateTime $windowOwnerCreateTime -ProcessMap $map) {
            if ($seen.Add($windowOwnerPid)) { $livePids.Add($windowOwnerPid) }
        }
        foreach ($kv in $trackedChildren.GetEnumerator()) {
            $cpid = $kv.Key
            $cinfo = $kv.Value
            if (Test-PidAliveWithCreateTime -CheckPid $cpid -ExpectedCreateTime $cinfo.CreateTimeTicks -ProcessMap $map) {
                if ($seen.Add($cpid)) { $livePids.Add($cpid) }
            }
        }
        return [PSCustomObject]@{
            Map      = $map
            LivePids = $livePids
            OwnerOk  = (Test-PidAliveWithCreateTime -CheckPid $windowOwnerPid -ExpectedCreateTime $windowOwnerCreateTime -ProcessMap $map)
        }
    }

    # Raise window initially so active rendering/animations run cleanly while settling
    [NorelTools.Capture.Win32]::BringToForeground($hwnd, $windowOwnerPid)

    if ($WaitSeconds -gt 0) {
        $waitSw = [System.Diagnostics.Stopwatch]::StartNew()
        $waitMs = $WaitSeconds * 1000
        while ($waitSw.ElapsedMilliseconds -lt $waitMs) {
            $tree = & $collectLiveTree
            if (-not $tree.OwnerOk) {
                throw "Target GUI process exited unexpectedly before capture (WindowOwnerPID=$windowOwnerPid)."
            }
            $rem = $waitMs - $waitSw.ElapsedMilliseconds
            if ($rem -gt 0) {
                [System.Threading.Thread]::Sleep([math]::Min(200, [int]$rem))
            }
        }
    }

    # Re-resolve handle and bring to foreground immediately prior to capture
    $preTree = & $collectLiveTree
    $latestHwnd = [NorelTools.Capture.Win32]::FindVisibleMainWindowForPids($preTree.LivePids.ToArray(), [IntPtr]::Zero)
    if ($latestHwnd -ne [IntPtr]::Zero) { $hwnd = $latestHwnd }

    [NorelTools.Capture.Win32]::BringToForeground($hwnd, $windowOwnerPid)
    [System.Threading.Thread]::Sleep(250)

    $outcome = [NorelTools.Capture.Win32]::CaptureWindowToPng($hwnd, $windowOwnerPid, $resolvedOut, [bool]$PreferScreenCapture)
    if (-not $outcome.Success) {
        throw "Window capture failed: $($outcome.Notes)"
    }

    # Cleanly close the window and verify exit
    $exitSw = [System.Diagnostics.Stopwatch]::StartNew()
    if (-not [NorelTools.Capture.Win32]::SendClose($hwnd)) {
        if (-not $proc.HasExited) { [void]$proc.CloseMainWindow() }
    }

    $closeTimeoutMs = 5000
    while ($exitSw.ElapsedMilliseconds -lt $closeTimeoutMs) {
        $snapCheck = [NorelTools.Capture.Win32]::SnapshotProcesses()
        $mapCheck = @{}
        foreach ($p in $snapCheck) { $mapCheck[$p.Pid] = $p }
        $ownerAlive = Test-PidAliveWithCreateTime -CheckPid $windowOwnerPid -ExpectedCreateTime $windowOwnerCreateTime -ProcessMap $mapCheck
        $rootAlive = Test-PidAliveWithCreateTime -CheckPid $targetPid -ExpectedCreateTime $targetCreateTime -ProcessMap $mapCheck
        if (-not $ownerAlive -and -not $rootAlive) {
            $exitSw.Stop()
            $cleanExit = $true
            $exitTimeMs = [math]::Round($exitSw.Elapsed.TotalMilliseconds, 1)
            if ($proc.HasExited) { $exitCode = $proc.ExitCode }
            break
        }
        [System.Threading.Thread]::Sleep(50)
    }

    # Brief grace check for children
    [System.Threading.Thread]::Sleep(200)
    $finalTree = & $collectLiveTree
    $orphanCount = $finalTree.LivePids.Count
    if ($orphanCount -gt 0) {
        $cleanExit = $false
        foreach ($spid in $finalTree.LivePids) {
            try { Stop-Process -Id $spid -Force -ErrorAction SilentlyContinue } catch { }
        }
    }
}
catch {
    if ($hwnd -ne [IntPtr]::Zero) {
        try { [void][NorelTools.Capture.Win32]::SendClose($hwnd) } catch { }
    }
    if ($targetPid -gt 0) {
        try {
            if (-not $proc.HasExited) {
                [void]$proc.WaitForExit(1000)
                if (-not $proc.HasExited) { $proc.Kill($true) }
            }
        } catch { }
    }
    if ($windowOwnerPid -gt 0 -and $windowOwnerPid -ne $targetPid) {
        try { Stop-Process -Id $windowOwnerPid -Force -ErrorAction SilentlyContinue } catch { }
    }
    foreach ($kv in $trackedChildren.GetEnumerator()) {
        try { Stop-Process -Id $kv.Key -Force -ErrorAction SilentlyContinue } catch { }
    }
    throw
}
finally {
    $proc.Dispose()
}

if (-not (Test-Path -LiteralPath $resolvedOut -PathType Leaf)) {
    throw "Expected screenshot PNG was not created: $resolvedOut"
}
$pngBytes = (Get-Item -LiteralPath $resolvedOut).Length
if ($pngBytes -le 0) {
    throw "Captured screenshot PNG is empty (0 bytes): $resolvedOut"
}

$summary = @(
    [PSCustomObject]@{ Field = "OutPath"; Value = $resolvedOut }
    [PSCustomObject]@{ Field = "Dimensions"; Value = "$($outcome.Width)x$($outcome.Height)" }
    [PSCustomObject]@{ Field = "FileSize"; Value = "$([math]::Round($pngBytes / 1KB, 1)) KiB ($pngBytes bytes)" }
    [PSCustomObject]@{ Field = "CaptureMethod"; Value = "$($outcome.Method) (fallback=$($outcome.UsedFallback))" }
    [PSCustomObject]@{ Field = "PixelCheck"; Value = "InteriorNonBlack=$($outcome.InteriorNonBlackPct)%, UniqueColors=$($outcome.InteriorUniqueColors)" }
    [PSCustomObject]@{ Field = "Notes"; Value = $outcome.Notes }
    [PSCustomObject]@{ Field = "CleanExit"; Value = "$cleanExit (exit_time=${exitTimeMs}ms, code=$exitCode, orphan_count=$orphanCount)" }
)

Write-Host ""
Write-Host "=== Window Capture Summary ===" -ForegroundColor Cyan
$summary | Format-Table -AutoSize | Out-String | Write-Host

if ($orphanCount -gt 0) {
    Write-Error "Window captured, but process failed clean exit verification (orphan_count=$orphanCount)."
    exit 2
}

exit 0
