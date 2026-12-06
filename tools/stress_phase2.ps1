<#
.SYNOPSIS
    Phase 2 Windows 11 Win32 interactive stress, memory-drift, idle-CPU, and
    overlay anti-bleed-through regression script for norel-studio.

.DESCRIPTION
    Executes 3 honest, real-machine Windows 11 verification suites against a
    built norel-studio executable (gpui-fast or gpui-pre):
      1. Rapid-Click Interruption, Memory Drift & Settled Idle CPU Stress
         (--page motion --preset tonal --seed indigo --theme dark):
         - Measures cold baseline PrivateWS_MiB (Win32 PROCESS_MEMORY_COUNTERS_EX2).
         - Runs two consecutive 16-click rapid alternating bursts (~60ms cadence)
           across Motion & Feedback Lab targets (interrupting springs/ripples
           mid-flight): Burst 1 warms one-time D3D11/DirectWrite caches, Burst 2
           measures true steady-state leak drift (<= MaxMemoryDeltaMiB).
         - Runs two consecutive 12-click rapid alternating bursts across
           NorelNavRail targets (Colors <-> Bench <-> Motion) to stress gliding
           indicator interruption and verify repeat-burst drift <= MaxMemoryDeltaMiB.
         - Samples settled foreground idle CPU % over IdleCpuSeconds via Win32
           GetProcessTimes (verifying animation frames stop cleanly near 0%).
      2. Window Deactivation / Minimized Background Idle CPU Check:
         - Minimizes/deactivates the window (SW_MINIMIZE) and measures
           background CPU % over BackgroundCpuSeconds (must stay < MaxIdleCpuPct).
      3. Overlay Anti-Bleed-Through Regression (Sheet + Dialog):
         - Runs --page workbench --preset tonal --seed sage --theme light --open-sheet
           and --page workbench --preset precision --theme dark --open-dialog.
         - Captures PrintWindow(PW_RENDERFULLCONTENT) before & after injecting
           WM_RBUTTONDOWN + 8x WM_MOUSEWHEEL over both overlay and backdrop above
           the 10k VirtualList; verifies < 0.5% pixel change in the darkened list
           region behind the backdrop (0 scroll bleed-through).
         - Dismisses cleanly via Esc (with backdrop click fallback), verifies
           visual dismissal via pixel diff, closes via WM_CLOSE, and confirms
           orphan_count = 0 across all runs.

.PARAMETER ExePath
    Path to norel-studio executable. If omitted, auto-discovers
    <cargo target_directory>/release/norel-studio.exe.

.PARAMETER OutJson
    Optional output path for structured JSON stress results.

.PARAMETER ScreenshotDir
    Optional directory to save diagnostic PNG captures from Test 1 and Test 3.

.PARAMETER MotionTargets
    Optional logical pixel coordinates ("x,y") for Test 1 Motion Lab rapid clicks.

.PARAMETER NavTargets
    Optional logical pixel coordinates ("x,y") for Test 1 NorelNavRail rapid clicks
    (default: Tonal rail Colors "40,79", Bench "40,451", Motion "40,203").

.PARAMETER RapidClickCount
    Number of rapid clicks in the Motion Lab burst (default: 16).

.PARAMETER ClickIntervalMs
    Milliseconds between rapid clicks to interrupt springs mid-flight (default: 60).

.PARAMETER WarmupSeconds
    Seconds to settle after window launch before taking baseline metrics (default: 3).

.PARAMETER SettleSeconds
    Seconds to wait after rapid click bursts for springs to settle (default: 2).

.PARAMETER IdleCpuSeconds
    Duration in seconds to measure settled foreground idle CPU % (default: 3).

.PARAMETER BackgroundCpuSeconds
    Duration in seconds to measure minimized/deactivated background CPU % (default: 2).

.PARAMETER MaxMemoryDeltaMiB
    Maximum allowed PrivateWS_MiB growth across stress bursts (default: 3.0).

.PARAMETER MaxIdleCpuPct
    Maximum allowed total-machine idle/background CPU % (default: 1.0).

.PARAMETER StartupTimeoutSeconds
    Maximum seconds to wait for a visible main window (default: 30).

.EXAMPLE
    pwsh -NoLogo -NoProfile -File tools/stress_phase2.ps1 `
        -OutJson "stress_phase2_fast.json" `
        -ScreenshotDir "stress_shots"

.EXAMPLE
    pwsh -NoLogo -NoProfile -File tools/stress_phase2.ps1 `
        -ExePath "target\release\norel-studio.exe"
#>

[CmdletBinding()]
param(
    [string]$ExePath = "",

    [string]$OutJson = "",

    [string]$ScreenshotDir = "",

    [string[]]$MotionTargets = @("170,205", "136,428", "812,430", "870,430"),

    [string[]]$NavTargets = @("40,79", "40,451", "40,203"),

    [ValidateRange(4, 100)]
    [int]$RapidClickCount = 16,

    [ValidateRange(20, 500)]
    [int]$ClickIntervalMs = 60,

    [ValidateRange(1, 30)]
    [int]$WarmupSeconds = 3,

    [ValidateRange(1, 30)]
    [int]$SettleSeconds = 2,

    [ValidateRange(1, 30)]
    [int]$IdleCpuSeconds = 3,

    [ValidateRange(1, 30)]
    [int]$BackgroundCpuSeconds = 2,

    [double]$MaxMemoryDeltaMiB = 3.0,

    [double]$MaxIdleCpuPct = 1.0,

    [ValidateRange(1, 120)]
    [int]$StartupTimeoutSeconds = 30
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

Add-Type -AssemblyName System.Drawing

if (-not ("NorelTools.StressPhase2.Win32" -as [type])) {
    $seenRefs = New-Object System.Collections.Generic.HashSet[string]
    $refs = New-Object System.Collections.Generic.List[string]
    foreach ($baseAsm in @([System.Drawing.Bitmap].Assembly, [System.Drawing.Rectangle].Assembly)) {
        if (-not [string]::IsNullOrEmpty($baseAsm.Location) -and $seenRefs.Add($baseAsm.Location)) {
            $refs.Add($baseAsm.Location)
        }
        foreach ($refName in $baseAsm.GetReferencedAssemblies()) {
            try {
                $loaded = [System.Reflection.Assembly]::Load($refName)
                if (-not [string]::IsNullOrEmpty($loaded.Location) -and $seenRefs.Add($loaded.Location)) {
                    $refs.Add($loaded.Location)
                }
            } catch { }
        }
    }
    foreach ($extraRef in @("System.Collections", "System.Runtime.InteropServices", "System.Threading.Thread")) {
        if ($seenRefs.Add($extraRef)) { $refs.Add($extraRef) }
    }

    Add-Type -ReferencedAssemblies $refs.ToArray() -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

namespace NorelTools.StressPhase2
{
    public struct MemoryMetrics
    {
        public bool Ok;
        public bool UsedEx2;
        public ulong PrivateWorkingSetBytes;
        public ulong WorkingSetBytes;
        public ulong CommitBytes;
    }

    public struct CpuTimes
    {
        public bool Ok;
        public ulong Kernel100Ns;
        public ulong User100Ns;
        public ulong Total100Ns { get { return Kernel100Ns + User100Ns; } }
    }

    public struct ProcEntry
    {
        public int Pid;
        public int ParentPid;
        public string Name;
        public long CreateTimeTicks;
    }

    public struct ClientGeometry
    {
        public int ClientWidth;
        public int ClientHeight;
        public uint Dpi;
        public double ScaleFactor;
    }

    public static class Win32
    {
        private const uint WM_CLOSE = 0x0010;
        private const uint WM_KEYDOWN = 0x0100;
        private const uint WM_KEYUP = 0x0101;
        private const uint WM_MOUSEMOVE = 0x0200;
        private const uint WM_LBUTTONDOWN = 0x0201;
        private const uint WM_LBUTTONUP = 0x0202;
        private const uint WM_RBUTTONDOWN = 0x0204;
        private const uint WM_RBUTTONUP = 0x0205;
        private const uint WM_MOUSEWHEEL = 0x020A;

        private const int MK_LBUTTON = 0x0001;
        private const int MK_RBUTTON = 0x0002;
        private const int VK_ESCAPE = 0x1B;

        private const uint GW_OWNER = 4;
        private const int GWL_EXSTYLE = -20;
        private const long WS_EX_TRANSPARENT = 0x00000020L;
        private const long WS_EX_TOOLWINDOW = 0x00000080L;
        private const long WS_EX_NOACTIVATE = 0x08000000L;

        private const int SW_MINIMIZE = 6;
        private const int SW_RESTORE = 9;
        private const int DWMWA_EXTENDED_FRAME_BOUNDS = 9;
        private const int DWMWA_CLOAKED = 14;
        private const uint PW_RENDERFULLCONTENT = 0x00000002;

        private const uint SWP_NOSIZE = 0x0001;
        private const uint SWP_NOMOVE = 0x0002;
        private const uint SWP_SHOWWINDOW = 0x0040;

        private const uint TH32CS_SNAPPROCESS = 0x00000002;
        private const uint PROCESS_QUERY_INFORMATION = 0x0400;
        private const uint PROCESS_QUERY_LIMITED_INFORMATION = 0x1000;
        private const uint PROCESS_VM_READ = 0x0010;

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
        public struct POINT
        {
            public int X;
            public int Y;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct FILETIME
        {
            public uint dwLowDateTime;
            public uint dwHighDateTime;
            public ulong ToUInt64() { return ((ulong)dwHighDateTime << 32) | dwLowDateTime; }
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct PROCESS_MEMORY_COUNTERS_EX
        {
            public uint cb;
            public uint PageFaultCount;
            public UIntPtr PeakWorkingSetSize;
            public UIntPtr WorkingSetSize;
            public UIntPtr QuotaPeakPagedPoolUsage;
            public UIntPtr QuotaPagedPoolUsage;
            public UIntPtr QuotaPeakNonPagedPoolUsage;
            public UIntPtr QuotaNonPagedPoolUsage;
            public UIntPtr PagefileUsage;
            public UIntPtr PeakPagefileUsage;
            public UIntPtr PrivateUsage;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct PROCESS_MEMORY_COUNTERS_EX2
        {
            public uint cb;
            public uint PageFaultCount;
            public UIntPtr PeakWorkingSetSize;
            public UIntPtr WorkingSetSize;
            public UIntPtr QuotaPeakPagedPoolUsage;
            public UIntPtr QuotaPagedPoolUsage;
            public UIntPtr QuotaPeakNonPagedPoolUsage;
            public UIntPtr QuotaNonPagedPoolUsage;
            public UIntPtr PagefileUsage;
            public UIntPtr PeakPagefileUsage;
            public UIntPtr PrivateUsage;
            public UIntPtr PrivateWorkingSetSize;
            public ulong SharedCommitUsage;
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
        private static extern uint GetDpiForWindow(IntPtr hWnd);

        [DllImport("user32.dll")]
        private static extern bool EnumWindows(EnumWindowsProc lpEnumFunc, IntPtr lParam);

        [DllImport("user32.dll")]
        private static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        public static extern bool IsWindowVisible(IntPtr hWnd);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        public static extern bool IsIconic(IntPtr hWnd);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetClientRect(IntPtr hWnd, out RECT lpRect);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool ClientToScreen(IntPtr hWnd, ref POINT lpPoint);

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

        [DllImport("psapi.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetProcessMemoryInfo(
            IntPtr hProcess, out PROCESS_MEMORY_COUNTERS_EX2 ppsmemCounters, uint cb);

        [DllImport("psapi.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetProcessMemoryInfo(
            IntPtr hProcess, out PROCESS_MEMORY_COUNTERS_EX ppsmemCounters, uint cb);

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

        public static IntPtr FindVisibleMainWindow(int pid)
        {
            IntPtr best = IntPtr.Zero;
            long bestScore = long.MinValue;

            EnumWindows((hWnd, lParam) =>
            {
                uint winPid;
                GetWindowThreadProcessId(hWnd, out winPid);
                if ((int)winPid != pid) return true;
                if (!IsUsableVisibleWindow(hWnd, 64)) return true;

                RECT r;
                if (!GetWindowRect(hWnd, out r)) return true;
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
                return true;
            }, IntPtr.Zero);

            return best;
        }

        public static ClientGeometry GetClientGeometry(IntPtr hWnd)
        {
            RECT cr;
            GetClientRect(hWnd, out cr);
            uint dpi = 96;
            try
            {
                uint d = GetDpiForWindow(hWnd);
                if (d >= 72) dpi = d;
            }
            catch { }

            return new ClientGeometry
            {
                ClientWidth = cr.Width,
                ClientHeight = cr.Height,
                Dpi = dpi,
                ScaleFactor = dpi / 96.0
            };
        }

        public static void BringToForeground(IntPtr hWnd, int targetPid)
        {
            if (hWnd == IntPtr.Zero) return;
            if (IsIconic(hWnd)) ShowWindow(hWnd, SW_RESTORE);

            AllowSetForegroundWindow(targetPid);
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
                if (fgThread != 0 && fgThread != curThread) attachedFg = AttachThreadInput(curThread, fgThread, true);
                if (tgtThread != 0 && tgtThread != curThread) attachedTgt = AttachThreadInput(curThread, tgtThread, true);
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

        public static bool MinimizeWindow(IntPtr hWnd)
        {
            if (hWnd == IntPtr.Zero) return false;
            return ShowWindow(hWnd, SW_MINIMIZE);
        }

        public static bool RestoreWindow(IntPtr hWnd)
        {
            if (hWnd == IntPtr.Zero) return false;
            return ShowWindow(hWnd, SW_RESTORE);
        }

        private static IntPtr MakeLParam(int x, int y)
        {
            int packed = (y << 16) | (x & 0xFFFF);
            return new IntPtr(packed);
        }

        public static void SendLeftClickLogical(IntPtr hWnd, double logicalX, double logicalY)
        {
            ClientGeometry g = GetClientGeometry(hWnd);
            int px = Math.Max(1, Math.Min(g.ClientWidth - 2, (int)Math.Round(logicalX * g.ScaleFactor)));
            int py = Math.Max(1, Math.Min(g.ClientHeight - 2, (int)Math.Round(logicalY * g.ScaleFactor)));
            IntPtr lp = MakeLParam(px, py);

            PostMessageW(hWnd, WM_MOUSEMOVE, IntPtr.Zero, lp);
            PostMessageW(hWnd, WM_LBUTTONDOWN, new IntPtr(MK_LBUTTON), lp);
            Thread.Sleep(12);
            PostMessageW(hWnd, WM_LBUTTONUP, IntPtr.Zero, lp);
        }

        public static void SendRightClickLogical(IntPtr hWnd, double logicalX, double logicalY)
        {
            ClientGeometry g = GetClientGeometry(hWnd);
            int px = Math.Max(1, Math.Min(g.ClientWidth - 2, (int)Math.Round(logicalX * g.ScaleFactor)));
            int py = Math.Max(1, Math.Min(g.ClientHeight - 2, (int)Math.Round(logicalY * g.ScaleFactor)));
            IntPtr lp = MakeLParam(px, py);

            PostMessageW(hWnd, WM_MOUSEMOVE, IntPtr.Zero, lp);
            PostMessageW(hWnd, WM_RBUTTONDOWN, new IntPtr(MK_RBUTTON), lp);
            Thread.Sleep(12);
            PostMessageW(hWnd, WM_RBUTTONUP, IntPtr.Zero, lp);
        }

        public static void SendMouseWheelLogical(IntPtr hWnd, double logicalX, double logicalY, int notches, int delayMs)
        {
            ClientGeometry g = GetClientGeometry(hWnd);
            int px = Math.Max(1, Math.Min(g.ClientWidth - 2, (int)Math.Round(logicalX * g.ScaleFactor)));
            int py = Math.Max(1, Math.Min(g.ClientHeight - 2, (int)Math.Round(logicalY * g.ScaleFactor)));

            // Move cursor in client coordinates first, then send WM_MOUSEWHEEL in screen coordinates
            PostMessageW(hWnd, WM_MOUSEMOVE, IntPtr.Zero, MakeLParam(px, py));

            var pt = new POINT { X = px, Y = py };
            ClientToScreen(hWnd, ref pt);
            IntPtr screenLp = MakeLParam(pt.X, pt.Y);

            int step = notches >= 0 ? 120 : -120;
            int count = Math.Abs(notches);
            int wParamInt = unchecked((int)(((uint)(ushort)(short)step) << 16));
            IntPtr wp = new IntPtr(wParamInt);

            for (int i = 0; i < count; i++)
            {
                PostMessageW(hWnd, WM_MOUSEWHEEL, wp, screenLp);
                if (delayMs > 0) Thread.Sleep(delayMs);
            }
        }

        public static void SendEscapeKey(IntPtr hWnd)
        {
            // Scan code for Escape = 0x01
            PostMessageW(hWnd, WM_KEYDOWN, new IntPtr(VK_ESCAPE), new IntPtr(0x00010001));
            Thread.Sleep(20);
            PostMessageW(hWnd, WM_KEYUP, new IntPtr(VK_ESCAPE), new IntPtr(unchecked((int)0xC0010001u)));
        }

        public static bool SendClose(IntPtr hWnd)
        {
            if (hWnd == IntPtr.Zero) return false;
            return PostMessageW(hWnd, WM_CLOSE, IntPtr.Zero, IntPtr.Zero);
        }

        public static Bitmap CaptureWindowBitmap(IntPtr hWnd)
        {
            RECT wr;
            if (!GetWindowRect(hWnd, out wr) || wr.Width <= 0 || wr.Height <= 0) return null;

            RECT ext;
            int hr = DwmGetWindowAttribute(hWnd, DWMWA_EXTENDED_FRAME_BOUNDS, out ext, Marshal.SizeOf<RECT>());
            if (hr != 0 || ext.Width <= 0 || ext.Height <= 0) ext = wr;

            using (var raw = new Bitmap(wr.Width, wr.Height, PixelFormat.Format32bppRgb))
            {
                bool ok;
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

                int x = Math.Max(0, Math.Min(ext.Left - wr.Left, raw.Width - 1));
                int y = Math.Max(0, Math.Min(ext.Top - wr.Top, raw.Height - 1));
                int w = Math.Max(1, Math.Min(ext.Width, raw.Width - x));
                int h = Math.Max(1, Math.Min(ext.Height, raw.Height - y));

                var dst = new Bitmap(w, h, PixelFormat.Format24bppRgb);
                using (var g = Graphics.FromImage(dst))
                {
                    g.CompositingMode = CompositingMode.SourceCopy;
                    g.InterpolationMode = InterpolationMode.NearestNeighbor;
                    g.DrawImage(raw, new Rectangle(0, 0, w, h), new Rectangle(x, y, w, h), GraphicsUnit.Pixel);
                }
                return dst;
            }
        }

        public static void SaveBitmapPng(Bitmap bmp, string outPath)
        {
            if (bmp != null && !string.IsNullOrEmpty(outPath))
            {
                bmp.Save(outPath, ImageFormat.Png);
            }
        }

        public static double ComputeRegionDiffPct(
            Bitmap a, Bitmap b,
            double xMinFrac, double xMaxFrac,
            double yMinFrac, double yMaxFrac,
            int channelTolerance)
        {
            if (a == null || b == null || a.Width != b.Width || a.Height != b.Height) return 100.0;

            int w = a.Width;
            int h = a.Height;
            var rect = new Rectangle(0, 0, w, h);
            BitmapData bda = a.LockBits(rect, ImageLockMode.ReadOnly, PixelFormat.Format24bppRgb);
            BitmapData bdb = b.LockBits(rect, ImageLockMode.ReadOnly, PixelFormat.Format24bppRgb);
            try
            {
                int strideA = bda.Stride;
                int strideB = bdb.Stride;
                byte[] bufA = new byte[Math.Abs(strideA) * h];
                byte[] bufB = new byte[Math.Abs(strideB) * h];
                Marshal.Copy(bda.Scan0, bufA, 0, bufA.Length);
                Marshal.Copy(bdb.Scan0, bufB, 0, bufB.Length);

                int x0 = Math.Max(0, (int)(w * xMinFrac));
                int x1 = Math.Min(w, Math.Max(x0 + 1, (int)(w * xMaxFrac)));
                int y0 = Math.Max(0, (int)(h * yMinFrac));
                int y1 = Math.Min(h, Math.Max(y0 + 1, (int)(h * yMaxFrac)));

                long total = 0;
                long changed = 0;
                for (int y = y0; y < y1; y += 2)
                {
                    int rowA = y * strideA;
                    int rowB = y * strideB;
                    for (int x = x0; x < x1; x += 2)
                    {
                        int ia = rowA + x * 3;
                        int ib = rowB + x * 3;
                        int db = Math.Abs(bufA[ia] - bufB[ib]);
                        int dg = Math.Abs(bufA[ia + 1] - bufB[ib + 1]);
                        int dr = Math.Abs(bufA[ia + 2] - bufB[ib + 2]);
                        total++;
                        if (dr > channelTolerance || dg > channelTolerance || db > channelTolerance)
                        {
                            changed++;
                        }
                    }
                }
                return total > 0 ? Math.Round((changed * 100.0) / total, 3) : 0.0;
            }
            finally
            {
                a.UnlockBits(bda);
                b.UnlockBits(bdb);
            }
        }

        public static long GetProcessCreateTimeTicks(int pid)
        {
            IntPtr h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
            if (h == IntPtr.Zero) return 0;
            try
            {
                FILETIME create, exit, kernel, user;
                if (!GetProcessTimes(h, out create, out exit, out kernel, out user)) return 0;
                return (long)create.ToUInt64();
            }
            finally
            {
                CloseHandle(h);
            }
        }

        public static CpuTimes ReadProcessCpuTimes(int pid)
        {
            var res = new CpuTimes { Ok = false };
            IntPtr h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
            if (h == IntPtr.Zero) return res;
            try
            {
                FILETIME create, exit, kernel, user;
                if (GetProcessTimes(h, out create, out exit, out kernel, out user))
                {
                    res.Ok = true;
                    res.Kernel100Ns = kernel.ToUInt64();
                    res.User100Ns = user.ToUInt64();
                }
            }
            finally
            {
                CloseHandle(h);
            }
            return res;
        }

        public static MemoryMetrics ReadMemoryMetrics(int pid)
        {
            var result = new MemoryMetrics();
            IntPtr h = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid);
            if (h == IntPtr.Zero) h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
            if (h == IntPtr.Zero) return result;

            try
            {
                var ex2 = new PROCESS_MEMORY_COUNTERS_EX2();
                ex2.cb = (uint)Marshal.SizeOf<PROCESS_MEMORY_COUNTERS_EX2>();
                if (GetProcessMemoryInfo(h, out ex2, ex2.cb))
                {
                    result.Ok = true;
                    result.UsedEx2 = true;
                    result.PrivateWorkingSetBytes = ex2.PrivateWorkingSetSize.ToUInt64();
                    result.WorkingSetBytes = ex2.WorkingSetSize.ToUInt64();
                    result.CommitBytes = ex2.PrivateUsage.ToUInt64();
                    return result;
                }

                var ex = new PROCESS_MEMORY_COUNTERS_EX();
                ex.cb = (uint)Marshal.SizeOf<PROCESS_MEMORY_COUNTERS_EX>();
                if (GetProcessMemoryInfo(h, out ex, ex.cb))
                {
                    result.Ok = true;
                    result.UsedEx2 = false;
                    result.WorkingSetBytes = ex.WorkingSetSize.ToUInt64();
                    result.CommitBytes = ex.PrivateUsage.ToUInt64();
                }
            }
            finally
            {
                CloseHandle(h);
            }
            return result;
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

[NorelTools.StressPhase2.Win32]::EnablePerMonitorDpiV2()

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

function Parse-PointList {
    param([string[]]$SpecList)
    $pts = New-Object System.Collections.Generic.List[object]
    foreach ($spec in $SpecList) {
        $parts = $spec -split ","
        if ($parts.Count -ne 2) {
            throw "Invalid coordinate '$spec' (expected 'x,y' in logical pixels)."
        }
        $pts.Add([PSCustomObject]@{
            X = [double]::Parse($parts[0].Trim(), [System.Globalization.CultureInfo]::InvariantCulture)
            Y = [double]::Parse($parts[1].Trim(), [System.Globalization.CultureInfo]::InvariantCulture)
        })
    }
    return ,$pts
}

function Read-PrivateWsMiB {
    param([int]$TargetPid)
    $m = [NorelTools.StressPhase2.Win32]::ReadMemoryMetrics($TargetPid)
    if (-not $m.Ok) { throw "Failed to read memory metrics for PID=$TargetPid." }
    if ($m.UsedEx2) {
        return [math]::Round(([double]$m.PrivateWorkingSetBytes) / 1MB, 2)
    }
    $cim = Get-CimInstance -ClassName Win32_PerfFormattedData_PerfProc_Process -Filter "IDProcess = $TargetPid" -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($null -ne $cim) {
        return [math]::Round(([double]$cim.WorkingSetPrivate) / 1MB, 2)
    }
    return [math]::Round(([double]$m.WorkingSetBytes) / 1MB, 2)
}

function Measure-ProcessCpuWindow {
    param(
        [int]$TargetPid,
        [int]$DurationSeconds,
        [System.Diagnostics.Process]$ProcessObj
    )
    $t0 = [NorelTools.StressPhase2.Win32]::ReadProcessCpuTimes($TargetPid)
    if (-not $t0.Ok) { throw "Failed to read initial CPU times for PID=$TargetPid." }
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $targetMs = $DurationSeconds * 1000
    while ($sw.ElapsedMilliseconds -lt $targetMs) {
        if ($ProcessObj.HasExited) {
            throw "Process exited unexpectedly during CPU measurement (PID=$TargetPid, ExitCode=$($ProcessObj.ExitCode))."
        }
        $rem = $targetMs - $sw.ElapsedMilliseconds
        if ($rem -gt 0) {
            [System.Threading.Thread]::Sleep([math]::Min(200, [int]$rem))
        }
    }
    $sw.Stop()
    $t1 = [NorelTools.StressPhase2.Win32]::ReadProcessCpuTimes($TargetPid)
    if (-not $t1.Ok) { throw "Failed to read final CPU times for PID=$TargetPid." }

    $cpuMs = ([double]($t1.Total100Ns - $t0.Total100Ns)) / 10000.0
    $wallMs = $sw.Elapsed.TotalMilliseconds
    $cores = [math]::Max(1, [System.Environment]::ProcessorCount)
    $singleCorePct = if ($wallMs -gt 0) { [math]::Round(($cpuMs / $wallMs) * 100.0, 3) } else { 0.0 }
    $totalMachinePct = if ($wallMs -gt 0) { [math]::Round(($cpuMs / ($wallMs * $cores)) * 100.0, 3) } else { 0.0 }

    return [PSCustomObject]@{
        CpuMs             = [math]::Round($cpuMs, 2)
        WallMs            = [math]::Round($wallMs, 1)
        LogicalCores      = $cores
        CpuPctSingleCore  = $singleCorePct
        CpuPctTotalMachine = $totalMachinePct
    }
}

function Start-StudioSession {
    param(
        [string]$ResolvedExe,
        [string[]]$CliArgs,
        [int]$StartupTimeoutSec,
        [int]$WarmupSec
    )
    $psi = [System.Diagnostics.ProcessStartInfo]::new()
    $psi.FileName = $ResolvedExe
    $psi.UseShellExecute = $false
    $psi.WorkingDirectory = (Get-Location).Path
    foreach ($a in $CliArgs) {
        if ($null -ne $a) { $psi.ArgumentList.Add($a) }
    }

    $proc = [System.Diagnostics.Process]::new()
    $proc.StartInfo = $psi
    if (-not $proc.Start()) {
        throw "Failed to launch: $ResolvedExe"
    }
    $pidVal = $proc.Id
    $createTicks = [NorelTools.StressPhase2.Win32]::GetProcessCreateTimeTicks($pidVal)

    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $hwnd = [IntPtr]::Zero
    $timeoutMs = $StartupTimeoutSec * 1000
    while ($sw.ElapsedMilliseconds -lt $timeoutMs) {
        if ($proc.HasExited) {
            throw "Process exited before creating a visible window (PID=$pidVal, ExitCode=$($proc.ExitCode))."
        }
        $found = [NorelTools.StressPhase2.Win32]::FindVisibleMainWindow($pidVal)
        if ($found -ne [IntPtr]::Zero) {
            $hwnd = $found
            break
        }
        [System.Threading.Thread]::Sleep(15)
    }

    if ($hwnd -eq [IntPtr]::Zero) {
        try { $proc.Kill($true) } catch { }
        throw "Timed out waiting for visible window from PID=$pidVal."
    }

    [NorelTools.StressPhase2.Win32]::BringToForeground($hwnd, $pidVal)
    if ($WarmupSec -gt 0) {
        $wsw = [System.Diagnostics.Stopwatch]::StartNew()
        $wms = $WarmupSec * 1000
        while ($wsw.ElapsedMilliseconds -lt $wms) {
            if ($proc.HasExited) {
                throw "Process exited during warmup (PID=$pidVal, ExitCode=$($proc.ExitCode))."
            }
            $rem = $wms - $wsw.ElapsedMilliseconds
            if ($rem -gt 0) { [System.Threading.Thread]::Sleep([math]::Min(200, [int]$rem)) }
        }
    }

    $geom = [NorelTools.StressPhase2.Win32]::GetClientGeometry($hwnd)
    return [PSCustomObject]@{
        Process     = $proc
        Pid         = $pidVal
        CreateTicks = $createTicks
        Hwnd        = $hwnd
        Geometry    = $geom
    }
}

function Close-StudioSession {
    param([PSCustomObject]$Session)
    $proc = $Session.Process
    $pidVal = $Session.Pid
    $createTicks = $Session.CreateTicks
    $hwnd = $Session.Hwnd

    $cleanExit = $false
    $exitTimeMs = -1.0
    $exitCode = $null
    $orphanCount = 0

    try {
        if ([NorelTools.StressPhase2.Win32]::IsIconic($hwnd)) {
            [void][NorelTools.StressPhase2.Win32]::RestoreWindow($hwnd)
            [System.Threading.Thread]::Sleep(150)
        }

        $exitSw = [System.Diagnostics.Stopwatch]::StartNew()
        [void][NorelTools.StressPhase2.Win32]::SendClose($hwnd)
        while ($exitSw.ElapsedMilliseconds -lt 5000) {
            if ($proc.HasExited) {
                $exitSw.Stop()
                $cleanExit = $true
                $exitTimeMs = [math]::Round($exitSw.Elapsed.TotalMilliseconds, 1)
                $exitCode = $proc.ExitCode
                break
            }
            [System.Threading.Thread]::Sleep(50)
        }

        [System.Threading.Thread]::Sleep(200)
        $snap = [NorelTools.StressPhase2.Win32]::SnapshotProcesses()
        $survivors = New-Object System.Collections.Generic.List[int]
        foreach ($entry in $snap) {
            if ($entry.Pid -eq $pidVal -and ($createTicks -eq 0 -or $entry.CreateTimeTicks -eq $createTicks)) {
                $survivors.Add($entry.Pid)
            } elseif ($entry.ParentPid -eq $pidVal -and ($createTicks -eq 0 -or $entry.CreateTimeTicks -ge $createTicks)) {
                $survivors.Add($entry.Pid)
            }
        }

        $orphanCount = $survivors.Count
        if ($orphanCount -gt 0) {
            $cleanExit = $false
            foreach ($spid in $survivors) {
                try { Stop-Process -Id $spid -Force -ErrorAction SilentlyContinue } catch { }
            }
        }
    }
    finally {
        $proc.Dispose()
    }

    return [PSCustomObject]@{
        CleanExit   = $cleanExit
        ExitTimeMs  = $exitTimeMs
        ExitCode    = $exitCode
        OrphanCount = $orphanCount
    }
}

function Invoke-OverlayRegression {
    param(
        [string]$CaseName,
        [string]$ResolvedExe,
        [string[]]$CliArgs,
        [double]$OverlayClickX,
        [double]$OverlayClickY,
        [double]$BackdropClickX,
        [double]$BackdropClickY,
        [string]$ShotDir,
        [int]$StartupTimeoutSec,
        [int]$WarmupSec
    )
    Write-Host ""
    Write-Host ">>> [Test 3: $CaseName] Launching with: $($CliArgs -join ' ')" -ForegroundColor Cyan

    $session = Start-StudioSession -ResolvedExe $ResolvedExe -CliArgs $CliArgs -StartupTimeoutSec $StartupTimeoutSec -WarmupSec $WarmupSec
    $bmpBefore = $null
    $bmpAfterWheel = $null
    $bmpAfterDismiss = $null
    $closeRes = $null

    try {
        [NorelTools.StressPhase2.Win32]::BringToForeground($session.Hwnd, $session.Pid)
        [System.Threading.Thread]::Sleep(250)

        $bmpBefore = [NorelTools.StressPhase2.Win32]::CaptureWindowBitmap($session.Hwnd)
        if ($null -eq $bmpBefore) { throw "${CaseName}: PrintWindow before-capture returned null." }
        if (-not [string]::IsNullOrWhiteSpace($ShotDir)) {
            [NorelTools.StressPhase2.Win32]::SaveBitmapPng($bmpBefore, (Join-Path $ShotDir "${CaseName}_1_open.png"))
        }

        # Inject WM_RBUTTONDOWN + 8x WM_MOUSEWHEEL down over BOTH the overlay surface and darkened backdrop
        [NorelTools.StressPhase2.Win32]::SendRightClickLogical($session.Hwnd, $OverlayClickX, $OverlayClickY)
        [NorelTools.StressPhase2.Win32]::SendMouseWheelLogical($session.Hwnd, $OverlayClickX, $OverlayClickY, -8, 25)
        [NorelTools.StressPhase2.Win32]::SendRightClickLogical($session.Hwnd, $BackdropClickX, $BackdropClickY)
        [NorelTools.StressPhase2.Win32]::SendMouseWheelLogical($session.Hwnd, $BackdropClickX, $BackdropClickY, -8, 25)
        [System.Threading.Thread]::Sleep(450)

        if ($session.Process.HasExited) {
            throw "${CaseName}: process crashed during overlay wheel/right-click injection."
        }

        $bmpAfterWheel = [NorelTools.StressPhase2.Win32]::CaptureWindowBitmap($session.Hwnd)
        if ($null -eq $bmpAfterWheel) { throw "${CaseName}: PrintWindow after-wheel capture returned null." }

        # Measure pixel drift over the darkened 10k VirtualList area behind the backdrop (x: 18%..44%, y: 42%..85%)
        # — avoids the centered upper Dialog AND right-hand Sheet while inspecting visible 10k list rows.
        $backdropListDiffPct = [NorelTools.StressPhase2.Win32]::ComputeRegionDiffPct(
            $bmpBefore, $bmpAfterWheel, 0.18, 0.44, 0.42, 0.85, 6
        )

        # Dismiss cleanly via Escape first; if overlay stayed open, fall back to backdrop click
        $dismissMethod = "Esc"
        [NorelTools.StressPhase2.Win32]::SendEscapeKey($session.Hwnd)
        [System.Threading.Thread]::Sleep(600)
        $bmpAfterDismiss = [NorelTools.StressPhase2.Win32]::CaptureWindowBitmap($session.Hwnd)
        $dismissDiffPct = [NorelTools.StressPhase2.Win32]::ComputeRegionDiffPct(
            $bmpAfterWheel, $bmpAfterDismiss, 0.15, 0.90, 0.12, 0.90, 8
        )

        if ($dismissDiffPct -lt 3.0) {
            if ($null -ne $bmpAfterDismiss) { $bmpAfterDismiss.Dispose(); $bmpAfterDismiss = $null }
            $dismissMethod = "BackdropClick"
            [NorelTools.StressPhase2.Win32]::SendLeftClickLogical($session.Hwnd, $BackdropClickX, $BackdropClickY)
            [System.Threading.Thread]::Sleep(600)
            $bmpAfterDismiss = [NorelTools.StressPhase2.Win32]::CaptureWindowBitmap($session.Hwnd)
            $dismissDiffPct = [NorelTools.StressPhase2.Win32]::ComputeRegionDiffPct(
                $bmpAfterWheel, $bmpAfterDismiss, 0.15, 0.90, 0.12, 0.90, 8
            )
        }

        if (-not [string]::IsNullOrWhiteSpace($ShotDir) -and $null -ne $bmpAfterDismiss) {
            [NorelTools.StressPhase2.Win32]::SaveBitmapPng($bmpAfterDismiss, (Join-Path $ShotDir "${CaseName}_2_dismissed.png"))
        }

        $closeRes = Close-StudioSession -Session $session
        $bleedPass = ($backdropListDiffPct -lt 0.5)
        $dismissPass = ($dismissDiffPct -ge 3.0)
        $exitPass = ($closeRes.CleanExit -and $closeRes.OrphanCount -eq 0)
        $overallPass = ($bleedPass -and $dismissPass -and $exitPass)

        $statusColor = if ($overallPass) { "Green" } else { "Red" }
        Write-Host ("    [{0}] {1}: backdrop_list_diff={2}% (limit <0.5%), dismiss={3} (diff={4}%), clean_exit={5} ({6}ms), orphans={7}" -f `
            $(if ($overallPass) { "PASS" } else { "FAIL" }), $CaseName, $backdropListDiffPct, $dismissMethod, $dismissDiffPct, `
            $closeRes.CleanExit, $closeRes.ExitTimeMs, $closeRes.OrphanCount) -ForegroundColor $statusColor

        return [ordered]@{
            case_name              = $CaseName
            args                   = @($CliArgs)
            backdrop_list_diff_pct = $backdropListDiffPct
            zero_bleed_pass        = $bleedPass
            dismiss_method         = $dismissMethod
            dismiss_diff_pct       = $dismissDiffPct
            dismiss_pass           = $dismissPass
            clean_exit             = $closeRes.CleanExit
            exit_time_ms           = $closeRes.ExitTimeMs
            exit_code              = $closeRes.ExitCode
            orphan_count           = $closeRes.OrphanCount
            pass                   = $overallPass
        }
    }
    catch {
        if ($null -eq $closeRes) {
            try { [void](Close-StudioSession -Session $session) } catch { }
        }
        throw
    }
    finally {
        if ($null -ne $bmpBefore) { $bmpBefore.Dispose() }
        if ($null -ne $bmpAfterWheel) { $bmpAfterWheel.Dispose() }
        if ($null -ne $bmpAfterDismiss) { $bmpAfterDismiss.Dispose() }
    }
}

$resolvedExe = Resolve-ExecutablePath -PathOrName $ExePath
$motionPts = Parse-PointList -SpecList $MotionTargets
$navPts = Parse-PointList -SpecList $NavTargets

$resolvedShotDir = ""
if (-not [string]::IsNullOrWhiteSpace($ScreenshotDir)) {
    $resolvedShotDir = [System.IO.Path]::GetFullPath($ScreenshotDir)
    New-Item -ItemType Directory -Path $resolvedShotDir -Force | Out-Null
}

Write-Host "=== Phase 2 Windows 11 Interactive Stress & Regression Suite ===" -ForegroundColor Yellow
Write-Host "Executable: $resolvedExe"

# ==============================================================================
# TEST 1 & TEST 2: Rapid-Click Interruption, Memory Drift, Idle CPU & Background CPU
# ==============================================================================
$t1Args = @("--page", "motion", "--preset", "tonal", "--seed", "indigo", "--theme", "dark")
Write-Host ""
Write-Host ">>> [Test 1 & Test 2] Launching: $($t1Args -join ' ')" -ForegroundColor Cyan

$session1 = Start-StudioSession -ResolvedExe $resolvedExe -CliArgs $t1Args -StartupTimeoutSec $StartupTimeoutSeconds -WarmupSec $WarmupSeconds
$test1 = $null
$test2 = $null
$bmpT1End = $null
$close1 = $null

try {
    [NorelTools.StressPhase2.Win32]::BringToForeground($session1.Hwnd, $session1.Pid)
    [System.Threading.Thread]::Sleep(250)

    # IMPORTANT: Do NOT call PrintWindow before/between memory reads — PrintWindow allocates a
    # one-time ~3.7 MiB DWM/D3D11 readback surface inside the target process (observer effect).
    $coldInitialPws = Read-PrivateWsMiB -TargetPid $session1.Pid

    # Burst 1A (warmup): 16 rapid alternating clicks (~60ms) across Motion & Feedback Lab targets
    # Warms one-time D3D11 backbuffer/glyph/first-animation caches before measuring steady-state drift.
    Write-Host ("    Sending Motion Lab rapid burst #1 ({0} clicks, {1}ms cadence, cache warmup)..." -f $RapidClickCount, $ClickIntervalMs)
    for ($i = 0; $i -lt $RapidClickCount; $i++) {
        if ($session1.Process.HasExited) {
            throw "Process crashed during Motion Lab burst #1 at click #$($i + 1)."
        }
        $pt = $motionPts[$i % $motionPts.Count]
        [NorelTools.StressPhase2.Win32]::SendLeftClickLogical($session1.Hwnd, $pt.X, $pt.Y)
        [System.Threading.Thread]::Sleep($ClickIntervalMs)
    }
    [System.Threading.Thread]::Sleep($SettleSeconds * 1000)
    if ($session1.Process.HasExited) { throw "Process exited while settling after Motion Lab burst #1." }
    $motionWarmupPws = Read-PrivateWsMiB -TargetPid $session1.Pid
    $firstInteractionDelta = [math]::Round($motionWarmupPws - $coldInitialPws, 2)

    # Burst 1B (steady-state leak check): second identical 16-click rapid alternating burst
    Write-Host ("    Sending Motion Lab rapid burst #2 ({0} clicks, {1}ms cadence, steady-state leak check)..." -f $RapidClickCount, $ClickIntervalMs)
    for ($i = 0; $i -lt $RapidClickCount; $i++) {
        if ($session1.Process.HasExited) {
            throw "Process crashed during Motion Lab burst #2 at click #$($i + 1)."
        }
        $pt = $motionPts[$i % $motionPts.Count]
        [NorelTools.StressPhase2.Win32]::SendLeftClickLogical($session1.Hwnd, $pt.X, $pt.Y)
        [System.Threading.Thread]::Sleep($ClickIntervalMs)
    }
    [System.Threading.Thread]::Sleep($SettleSeconds * 1000)
    if ($session1.Process.HasExited) { throw "Process exited while settling after Motion Lab burst #2." }
    $motionPostPws = Read-PrivateWsMiB -TargetPid $session1.Pid
    $motionSteadyDrift = [math]::Round($motionPostPws - $motionWarmupPws, 2)

    # Burst 1C: Rapid NorelNavRail gliding-capsule retargeting (Colors <-> Bench <-> Motion), Burst 1 + Burst 2
    Write-Host ("    Sending rapid NorelNavRail bursts (2x12 clicks, {0}ms cadence) across Colors <-> Bench <-> Motion..." -f $ClickIntervalMs)
    $navBurstClicks = 12
    for ($i = 0; $i -lt $navBurstClicks; $i++) {
        if ($session1.Process.HasExited) { throw "Process crashed during NavRail burst #1 at click #$($i + 1)." }
        $pt = $navPts[$i % $navPts.Count]
        [NorelTools.StressPhase2.Win32]::SendLeftClickLogical($session1.Hwnd, $pt.X, $pt.Y)
        [System.Threading.Thread]::Sleep($ClickIntervalMs)
    }
    $landPt = $navPts[$navPts.Count - 1]
    [NorelTools.StressPhase2.Win32]::SendLeftClickLogical($session1.Hwnd, $landPt.X, $landPt.Y)
    [System.Threading.Thread]::Sleep($SettleSeconds * 1000)
    if ($session1.Process.HasExited) { throw "Process exited after NavRail burst #1." }
    $navWarmupPws = Read-PrivateWsMiB -TargetPid $session1.Pid

    # Second identical rapid NavRail burst to measure pure repeat-stress memory drift (post lazy-init)
    for ($i = 0; $i -lt $navBurstClicks; $i++) {
        if ($session1.Process.HasExited) { throw "Process crashed during NavRail burst #2 at click #$($i + 1)." }
        $pt = $navPts[$i % $navPts.Count]
        [NorelTools.StressPhase2.Win32]::SendLeftClickLogical($session1.Hwnd, $pt.X, $pt.Y)
        [System.Threading.Thread]::Sleep($ClickIntervalMs)
    }
    [NorelTools.StressPhase2.Win32]::SendLeftClickLogical($session1.Hwnd, $landPt.X, $landPt.Y)
    [System.Threading.Thread]::Sleep($SettleSeconds * 1000)
    if ($session1.Process.HasExited) { throw "Process exited after NavRail burst #2." }

    $navPostPws = Read-PrivateWsMiB -TargetPid $session1.Pid
    $navSteadyDrift = [math]::Round($navPostPws - $navWarmupPws, 2)
    $totalDelta = [math]::Round($navPostPws - $coldInitialPws, 2)

    # Measure settled foreground idle CPU % over IdleCpuSeconds (before any PrintWindow call)
    Write-Host ("    Measuring settled foreground idle CPU over {0}s..." -f $IdleCpuSeconds)
    $idleCpu = Measure-ProcessCpuWindow -TargetPid $session1.Pid -DurationSeconds $IdleCpuSeconds -ProcessObj $session1.Process

    # Optional diagnostic screenshot AFTER memory & foreground idle CPU checks complete
    if (-not [string]::IsNullOrWhiteSpace($resolvedShotDir)) {
        $bmpT1End = [NorelTools.StressPhase2.Win32]::CaptureWindowBitmap($session1.Hwnd)
        if ($null -ne $bmpT1End) {
            [NorelTools.StressPhase2.Win32]::SaveBitmapPng($bmpT1End, (Join-Path $resolvedShotDir "test1_post_stress_settled.png"))
        }
    }

    # Test 2: Minimize/deactivate window and measure background idle CPU % over BackgroundCpuSeconds
    Write-Host ("    [Test 2] Minimizing/deactivating window and measuring background CPU over {0}s..." -f $BackgroundCpuSeconds)
    [void][NorelTools.StressPhase2.Win32]::MinimizeWindow($session1.Hwnd)
    [System.Threading.Thread]::Sleep(400)
    $isMinimized = [NorelTools.StressPhase2.Win32]::IsIconic($session1.Hwnd)
    $bgCpu = Measure-ProcessCpuWindow -TargetPid $session1.Pid -DurationSeconds $BackgroundCpuSeconds -ProcessObj $session1.Process

    $close1 = Close-StudioSession -Session $session1

    $t1MemPass = ($motionSteadyDrift -le $MaxMemoryDeltaMiB) -and ($navSteadyDrift -le $MaxMemoryDeltaMiB)
    $t1IdlePass = ($idleCpu.CpuPctTotalMachine -lt $MaxIdleCpuPct)
    $t1ExitPass = ($close1.CleanExit -and $close1.OrphanCount -eq 0)
    $t1Pass = ($t1MemPass -and $t1IdlePass -and $t1ExitPass)

    $t2BgPass = ($bgCpu.CpuPctTotalMachine -lt $MaxIdleCpuPct)
    $t2Pass = ($t2BgPass -and $t1ExitPass)

    Write-Host ("    [{0}] Test 1 (Rapid-Click & Settled Idle): cold={1} MiB -> motion_b1={2} MiB ({3:+#0.00;-#0.00;0.00} warmup) -> motion_b2={4} MiB (drift={5:+#0.00;-#0.00;0.00}); nav_b1={6} MiB -> nav_b2={7} MiB (drift={8:+#0.00;-#0.00;0.00}); idle_cpu={9}% ({10}% 1-core); orphans={11}" -f `
        $(if ($t1Pass) { "PASS" } else { "FAIL" }), $coldInitialPws, $motionWarmupPws, $firstInteractionDelta, $motionPostPws, $motionSteadyDrift, `
        $navWarmupPws, $navPostPws, $navSteadyDrift, $idleCpu.CpuPctTotalMachine, $idleCpu.CpuPctSingleCore, $close1.OrphanCount) -ForegroundColor $(if ($t1Pass) { "Green" } else { "Red" })
    Write-Host ("    [{0}] Test 2 (Deactivated/Minimized Background CPU): minimized={1}, bg_cpu={2}% total ({3}% 1-core, {4}ms cpu / {5}ms wall)" -f `
        $(if ($t2Pass) { "PASS" } else { "FAIL" }), $isMinimized, $bgCpu.CpuPctTotalMachine, $bgCpu.CpuPctSingleCore, $bgCpu.CpuMs, $bgCpu.WallMs) -ForegroundColor $(if ($t2Pass) { "Green" } else { "Red" })

    $test1 = [ordered]@{
        args                         = @($t1Args)
        client_size_px               = "$($session1.Geometry.ClientWidth)x$($session1.Geometry.ClientHeight)"
        dpi                          = $session1.Geometry.Dpi
        motion_click_count_per_burst = $RapidClickCount
        nav_burst_clicks_each        = $navBurstClicks
        click_interval_ms            = $ClickIntervalMs
        cold_initial_PrivateWS_MiB   = $coldInitialPws
        motion_warmup_PrivateWS_MiB  = $motionWarmupPws
        first_interaction_delta_MiB  = $firstInteractionDelta
        motion_post_PrivateWS_MiB    = $motionPostPws
        motion_steady_drift_MiB      = $motionSteadyDrift
        nav_warmup_PrivateWS_MiB     = $navWarmupPws
        nav_post_PrivateWS_MiB       = $navPostPws
        nav_steady_drift_MiB         = $navSteadyDrift
        total_cold_to_end_delta_MiB  = $totalDelta
        max_allowed_drift_MiB        = $MaxMemoryDeltaMiB
        memory_leak_guard_pass       = $t1MemPass
        settled_idle_cpu_pct         = $idleCpu.CpuPctTotalMachine
        settled_idle_cpu_1core_pct   = $idleCpu.CpuPctSingleCore
        settled_idle_cpu_ms          = $idleCpu.CpuMs
        idle_cpu_pass                = $t1IdlePass
        clean_exit                   = $close1.CleanExit
        exit_time_ms                 = $close1.ExitTimeMs
        exit_code                    = $close1.ExitCode
        orphan_count                 = $close1.OrphanCount
        pass                         = $t1Pass
    }

    $test2 = [ordered]@{
        minimized              = $isMinimized
        sample_seconds         = $BackgroundCpuSeconds
        bg_cpu_pct             = $bgCpu.CpuPctTotalMachine
        bg_cpu_1core_pct       = $bgCpu.CpuPctSingleCore
        bg_cpu_ms              = $bgCpu.CpuMs
        bg_wall_ms             = $bgCpu.WallMs
        max_allowed_bg_cpu_pct = $MaxIdleCpuPct
        pass                   = $t2Pass
    }
}
catch {
    if ($null -eq $close1) {
        try { [void](Close-StudioSession -Session $session1) } catch { }
    }
    throw
}
finally {
    if ($null -ne $bmpT1End) { $bmpT1End.Dispose() }
}

# ==============================================================================
# TEST 3: Overlay Anti-Bleed-Through Regression (Sheet + Dialog)
# ==============================================================================
$test3Sheet = Invoke-OverlayRegression `
    -CaseName "tonal_light_sage_sheet" `
    -ResolvedExe $resolvedExe `
    -CliArgs @("--page", "workbench", "--preset", "tonal", "--seed", "sage", "--theme", "light", "--open-sheet") `
    -OverlayClickX 1020 -OverlayClickY 380 `
    -BackdropClickX 380 -BackdropClickY 380 `
    -ShotDir $resolvedShotDir `
    -StartupTimeoutSec $StartupTimeoutSeconds `
    -WarmupSec $WarmupSeconds

$test3Dialog = Invoke-OverlayRegression `
    -CaseName "precision_dark_dialog" `
    -ResolvedExe $resolvedExe `
    -CliArgs @("--page", "workbench", "--preset", "precision", "--theme", "dark", "--open-dialog") `
    -OverlayClickX 600 -OverlayClickY 175 `
    -BackdropClickX 300 -BackdropClickY 480 `
    -ShotDir $resolvedShotDir `
    -StartupTimeoutSec $StartupTimeoutSeconds `
    -WarmupSec $WarmupSeconds

$allPassed = ($test1.pass -and $test2.pass -and $test3Sheet.pass -and $test3Dialog.pass)

$report = [ordered]@{
    timestamp_utc    = [DateTime]::UtcNow.ToString("o")
    exe_path         = $resolvedExe
    logical_cores    = [System.Environment]::ProcessorCount
    all_passed       = $allPassed
    test1_rapid_idle = $test1
    test2_bg_idle    = $test2
    test3_sheet      = $test3Sheet
    test3_dialog     = $test3Dialog
}

if (-not [string]::IsNullOrWhiteSpace($OutJson)) {
    $outFull = [System.IO.Path]::GetFullPath($OutJson)
    $outDir = [System.IO.Path]::GetDirectoryName($outFull)
    if (-not [string]::IsNullOrWhiteSpace($outDir) -and -not (Test-Path -LiteralPath $outDir)) {
        New-Item -ItemType Directory -Path $outDir -Force | Out-Null
    }
    $report | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $outFull -Encoding utf8NoBOM
}

$summaryRows = @(
    [PSCustomObject]@{
        Status = if ($test1.pass) { "PASS" } else { "FAIL" }
        Test   = "1. Rapid-Click & Memory/Idle CPU"
        Detail = "MotionDrift=$($test1.motion_steady_drift_MiB) MiB, NavDrift=$($test1.nav_steady_drift_MiB) MiB (limit <=$MaxMemoryDeltaMiB); IdleCPU=$($test1.settled_idle_cpu_pct)% ($($test1.settled_idle_cpu_1core_pct)% 1-core); Orphans=$($test1.orphan_count)"
    }
    [PSCustomObject]@{
        Status = if ($test2.pass) { "PASS" } else { "FAIL" }
        Test   = "2. Background/Minimized Idle CPU"
        Detail = "Minimized=$($test2.minimized); BgCPU=$($test2.bg_cpu_pct)% ($($test2.bg_cpu_1core_pct)% 1-core, limit <$MaxIdleCpuPct%)"
    }
    [PSCustomObject]@{
        Status = if ($test3Sheet.pass) { "PASS" } else { "FAIL" }
        Test   = "3a. Overlay Regression (Sheet)"
        Detail = "ListDiff=$($test3Sheet.backdrop_list_diff_pct)% (<0.5%); Dismiss=$($test3Sheet.dismiss_method) ($($test3Sheet.dismiss_diff_pct)%); Orphans=$($test3Sheet.orphan_count)"
    }
    [PSCustomObject]@{
        Status = if ($test3Dialog.pass) { "PASS" } else { "FAIL" }
        Test   = "3b. Overlay Regression (Dialog)"
        Detail = "ListDiff=$($test3Dialog.backdrop_list_diff_pct)% (<0.5%); Dismiss=$($test3Dialog.dismiss_method) ($($test3Dialog.dismiss_diff_pct)%); Orphans=$($test3Dialog.orphan_count)"
    }
)

Write-Host ""
Write-Host "=== Phase 2 Stress & Regression Summary ===" -ForegroundColor Yellow
$summaryRows | Format-Table -AutoSize | Out-String | Write-Host
if (-not [string]::IsNullOrWhiteSpace($OutJson)) {
    Write-Host "JSON written to: $([System.IO.Path]::GetFullPath($OutJson))" -ForegroundColor DarkGray
}

if (-not $allPassed) {
    Write-Host "RESULT: FAILED (one or more Phase 2 stress checks failed)." -ForegroundColor Red
    exit 1
}

Write-Host "RESULT: ALL PHASE 2 STRESS CHECKS PASSED." -ForegroundColor Green
exit 0
