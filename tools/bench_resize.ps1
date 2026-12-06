<#
.SYNOPSIS
    Honest Windows 11 drag-resize & programmatic SetWindowPos benchmark for norel-studio.

.DESCRIPTION
    Measures real Windows 11 window resize performance across one or more
    executables (e.g. norel-studio-gpui-fast.exe vs norel-studio-gpui-pre.exe)
    and pages (--page colors, --page overlays, --page workbench):

      Test A — Real Mouse Border-Drag (Win32 modal WM_ENTERSIZEMOVE loop):
        Probes WM_NCHITTEST to locate an exact HTRIGHT (11) or HTBOTTOMRIGHT (17)
        resize border pixel, injects real SendInput mouse drag sweeping +DragDeltaPx
        in Steps steps over ~1.0s and back in Steps steps over ~1.0s, while a
        high-rate background watcher tracks actual committed GetWindowRect
        geometry updates (size_commit_hz, avg/p95/max commit gap ms), DWM timing,
        CPU %, and PrivateWS_MiB (before / peak / after).

      Test B — Programmatic SetWindowPos Sweep (120Hz target, Steps steps):
        Drives synchronous SetWindowPos resize events paced to TargetHz (default
        120Hz = 8.33ms using timeBeginPeriod(1) + Stopwatch spin-wait) and
        measures avg / p50 / p95 / max ms per synchronous SetWindowPos call
        (directly exposing WM_SIZE -> ResizeBuffers -> layout/paint -> Present
        blocking latency), effective Hz, CPU %, and PrivateWS_MiB (before/peak/after).

      Test C — Real Modal Drag Cadence (WM_ENTERSIZEMOVE, NO manual RedrawWindow):
        Sends WM_ENTERSIZEMOVE, sweeps SetWindowPos across ModalSteps at
        ModalTargetHz (default 120 steps @ 120Hz = 1.0s; also supports 240Hz)
        WITHOUT calling RedrawWindow, then sends WM_EXITSIZEMOVE. Measures
        coalesced fast calls (<0.5ms), sync paint calls (>=3.0ms), SWP
        avg/p50/p95/max ms, effective Hz, DWM timing, CPU %, PrivateWS_MiB
        (before/peak/after), and post-exit settled idle CPU % (verifying
        zero lingering WM_TIMER / animation loop).

    Cleanly closes every spawned window via WM_CLOSE and verifies orphan_count = 0.

.PARAMETER ExePath
    One or more executable paths to benchmark (e.g. gpui-fast and gpui-pre binaries).
    If omitted, auto-discovers release binaries under <cargo target_directory>/release/.

.PARAMETER Pages
    Studio --page slugs to test (default: @("colors", "overlays", "workbench")).

.PARAMETER Preset
    Studio --preset value (default: "tonal").

.PARAMETER Theme
    Studio --theme value (default: "dark").

.PARAMETER Seed
    Studio --seed value (default: "indigo").

.PARAMETER Inspector
    Studio --inspector state: "open" or "closed" (default: "open").

.PARAMETER DragStepsPerLeg
    Mouse sweep steps per leg (out and back) in Test A (default: 60 -> 120 total).

.PARAMETER DragDurationPerLegMs
    Target duration in ms per leg in Test A (default: 1000 -> ~2.0s total drag).

.PARAMETER DragDeltaPx
    Horizontal resize sweep distance in physical pixels (default: 350).

.PARAMETER SetWindowPosSteps
    Number of synchronous SetWindowPos resize steps in Test B (default: 60).

.PARAMETER TargetHz
    Target refresh pace in Hz for Test B SetWindowPos sweep (default: 120).

.PARAMETER WarmupSeconds
    Seconds to settle after launch before running tests (default: 3).

.PARAMETER OutJson
    Optional output path to write full structured JSON benchmark results.

.PARAMETER SkipMouseDrag
    Skip Test A (real mouse border drag).

.PARAMETER SkipSetWindowPos
    Skip Test B (programmatic SetWindowPos sweep).

.EXAMPLE
    pwsh -NoLogo -NoProfile -File tools/bench_resize.ps1 `
        -OutJson "bench_resize_results.json"

.EXAMPLE
    pwsh -NoLogo -NoProfile -File tools/bench_resize.ps1 `
        -ExePath "target\release\norel-studio-gpui-fast.exe;target\release\norel-studio-gpui-pre.exe" `
        -Pages "colors,overlays,workbench" `
        -OutJson "bench_resize_results.json"
#>

[CmdletBinding()]
param(
    [string[]]$ExePath = @(),

    [string[]]$Pages = @("colors", "overlays", "workbench"),

    [string]$Preset = "tonal",

    [string]$Theme = "dark",

    [string]$Seed = "indigo",

    [ValidateSet("open", "closed")]
    [string]$Inspector = "open",

    [ValidateRange(10, 300)]
    [int]$DragStepsPerLeg = 60,

    [ValidateRange(200, 10000)]
    [int]$DragDurationPerLegMs = 1000,

    [ValidateRange(60, 800)]
    [int]$DragDeltaPx = 350,

    [ValidateRange(10, 300)]
    [int]$SetWindowPosSteps = 60,

    [ValidateRange(30, 240)]
    [int]$TargetHz = 120,

    [ValidateRange(20, 480)]
    [int]$ModalSteps = 120,

    [ValidateRange(30, 240)]
    [int]$ModalTargetHz = 120,

    [ValidateRange(1, 30)]
    [int]$WarmupSeconds = 3,

    [ValidateRange(1, 120)]
    [int]$StartupTimeoutSeconds = 30,

    [string]$OutJson = "",

    [switch]$DisableDirectComposition,

    [switch]$SkipMouseDrag,

    [switch]$SkipSetWindowPos,

    [switch]$SkipModalCadence
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

if (-not ("NorelTools.ResizeBench.Win32" -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

namespace NorelTools.ResizeBench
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

    public struct BorderProbeResult
    {
        public bool Found;
        public int ScreenX;
        public int ScreenY;
        public int HitCode;
        public string HitName;
    }

    public struct DragBenchmarkResult
    {
        public bool Engaged;
        public string Mode;
        public int SendInputError;
        public string HitName;
        public int HitCode;
        public int StartWidth;
        public int StartHeight;
        public int MinWidth;
        public int MaxWidth;
        public int EndWidth;
        public int WidthRangePx;
        public int RequestedSteps;
        public int ObservedSizeCommits;
        public double DragElapsedMs;
        public double SizeCommitHz;
        public double AvgCommitGapMs;
        public double P50CommitGapMs;
        public double P95CommitGapMs;
        public double MaxFreezeGapMs;
        public double AvgResizeMs;
        public double AvgPaintMs;
        public double P95FrameMs;
        public double MaxFrameMs;
        public double DwmRefreshHz;
        public long DwmFramesCompleteDelta;
        public long DwmFramesDroppedDelta;
        public double CpuPctTotalMachine;
        public double CpuPctSingleCore;
        public double CpuMs;
        public double PrivateWsBeforeMiB;
        public double PrivateWsPeakMiB;
        public double PrivateWsAfterMiB;
        public string Notes;
    }

    public struct SetWindowPosBenchmarkResult
    {
        public int Steps;
        public int TargetHz;
        public int StartWidth;
        public int StartHeight;
        public int MinWidth;
        public int MaxWidth;
        public int EndWidth;
        public double TotalElapsedMs;
        public double EffectiveHz;
        public double AvgCallMs;
        public double P50CallMs;
        public double P95CallMs;
        public double MaxCallMs;
        public long DwmFramesCompleteDelta;
        public long DwmFramesDroppedDelta;
        public double CpuPctTotalMachine;
        public double CpuPctSingleCore;
        public double CpuMs;
        public double PrivateWsBeforeMiB;
        public double PrivateWsPeakMiB;
        public double PrivateWsAfterMiB;
    }

    public struct ModalCadenceResult
    {
        public int Steps;
        public int TargetHz;
        public int StartWidth;
        public int StartHeight;
        public int MinWidth;
        public int MaxWidth;
        public int EndWidth;
        public double TotalElapsedMs;
        public double EffectiveHz;
        public double AvgCallMs;
        public double P50CallMs;
        public double P95CallMs;
        public double MaxCallMs;
        public int CoalescedFastCalls;
        public int MediumResizeCalls;
        public int SyncPaintCalls;
        public double CoalescedPct;
        public double SyncPaintHz;
        public double DwmRefreshHz;
        public long DwmFramesDisplayedDelta;
        public long DwmFramesAvailableDelta;
        public double CpuPctTotalMachine;
        public double CpuPctSingleCore;
        public double CpuMs;
        public double PostExitIdleCpuPct1Core;
        public double PrivateWsBeforeMiB;
        public double PrivateWsPeakMiB;
        public double PrivateWsAfterMiB;
    }

    public static class Win32
    {
        private const uint WM_CLOSE = 0x0010;
        private const uint WM_NCHITTEST = 0x0084;
        private const uint WM_ENTERSIZEMOVE = 0x0231;
        private const uint WM_EXITSIZEMOVE = 0x0232;
        private const int HTRIGHT = 11;
        private const int HTBOTTOMRIGHT = 17;
        private const uint RDW_INVALIDATE = 0x0001;
        private const uint RDW_UPDATENOW = 0x0100;

        private const uint GW_OWNER = 4;
        private const int GWL_EXSTYLE = -20;
        private const long WS_EX_TRANSPARENT = 0x00000020L;
        private const long WS_EX_TOOLWINDOW = 0x00000080L;
        private const long WS_EX_NOACTIVATE = 0x08000000L;

        private const int SW_RESTORE = 9;
        private const int DWMWA_EXTENDED_FRAME_BOUNDS = 9;
        private const int DWMWA_CLOAKED = 14;

        private const uint SWP_NOSIZE = 0x0001;
        private const uint SWP_NOMOVE = 0x0002;
        private const uint SWP_NOZORDER = 0x0004;
        private const uint SWP_NOACTIVATE = 0x0010;
        private const uint SWP_SHOWWINDOW = 0x0040;

        private const uint SMTO_ABORTIFHUNG = 0x0002;
        private const int SM_XVIRTUALSCREEN = 76;
        private const int SM_YVIRTUALSCREEN = 77;
        private const int SM_CXVIRTUALSCREEN = 78;
        private const int SM_CYVIRTUALSCREEN = 79;

        private const uint INPUT_MOUSE = 0;
        private const uint MOUSEEVENTF_MOVE = 0x0001;
        private const uint MOUSEEVENTF_LEFTDOWN = 0x0002;
        private const uint MOUSEEVENTF_LEFTUP = 0x0004;
        private const uint MOUSEEVENTF_VIRTUALDESK = 0x4000;
        private const uint MOUSEEVENTF_ABSOLUTE = 0x8000;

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
        private struct UNSIGNED_RATIO
        {
            public uint uiNumerator;
            public uint uiDenominator;
        }

        [StructLayout(LayoutKind.Sequential, Pack = 1)]
        private struct DWM_TIMING_INFO
        {
            public uint cbSize;
            public UNSIGNED_RATIO rateRefresh;
            public ulong qpcRefreshPeriod;
            public UNSIGNED_RATIO rateCompose;
            public ulong qpcVBlank;
            public ulong cRefresh;
            public uint cDXRefresh;
            public ulong qpcCompose;
            public ulong cFrame;
            public uint cDXPresent;
            public ulong cRefreshFrame;
            public ulong cFrameSubmitted;
            public uint cDXPresentSubmitted;
            public ulong cFrameConfirmed;
            public uint cDXPresentConfirmed;
            public ulong cRefreshConfirmed;
            public uint cDXRefreshConfirmed;
            public ulong cFramesLate;
            public uint cFramesOutstanding;
            public ulong cFrameDisplayed;
            public ulong qpcFrameDisplayed;
            public ulong cRefreshFrameDisplayed;
            public ulong cFrameComplete;
            public ulong qpcFrameComplete;
            public ulong cFramePending;
            public ulong qpcFramePending;
            public ulong cFramesDisplayed;
            public ulong cFramesComplete;
            public ulong cFramesPending;
            public ulong cFramesAvailable;
            public ulong cFramesDropped;
            public ulong cFramesMissed;
            public ulong cRefreshNextDisplayed;
            public ulong cRefreshNextPresented;
            public ulong cRefreshesDisplayed;
            public ulong cRefreshesPresented;
            public ulong cRefreshStarted;
            public ulong cPixelsReceived;
            public ulong cPixelsDrawn;
            public ulong cBuffersEmpty;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct MOUSEINPUT
        {
            public int dx;
            public int dy;
            public uint mouseData;
            public uint dwFlags;
            public uint time;
            public UIntPtr dwExtraInfo;
        }

        [StructLayout(LayoutKind.Explicit)]
        private struct INPUTUNION
        {
            [FieldOffset(0)]
            public MOUSEINPUT mi;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct INPUT
        {
            public uint type;
            public INPUTUNION u;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct FILETIME
        {
            public uint dwLowDateTime;
            public uint dwHighDateTime;
            public ulong ToUInt64() { return ((ulong)dwHighDateTime << 32) | dwLowDateTime; }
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

        [DllImport("winmm.dll")]
        private static extern uint timeBeginPeriod(uint uMilliseconds);

        [DllImport("winmm.dll")]
        private static extern uint timeEndPeriod(uint uMilliseconds);

        [DllImport("user32.dll")]
        private static extern IntPtr SetProcessDpiAwarenessContext(IntPtr value);

        [DllImport("user32.dll")]
        private static extern int GetSystemMetrics(int nIndex);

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
        public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);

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

        [DllImport("user32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        public static extern bool SetWindowPos(
            IntPtr hWnd, IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetCursorPos(out POINT lpPoint);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool SetCursorPos(int X, int Y);

        [DllImport("user32.dll", SetLastError = true)]
        private static extern uint SendInput(uint nInputs, INPUT[] pInputs, int cbSize);

        [DllImport("user32.dll", SetLastError = true)]
        private static extern IntPtr SendMessageTimeoutW(
            IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam,
            uint fuFlags, uint uTimeout, out IntPtr lpdwResult);

        [DllImport("user32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool PostMessageW(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);

        [DllImport("user32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool RedrawWindow(IntPtr hWnd, IntPtr lprcUpdate, IntPtr hrgnUpdate, uint flags);

        [DllImport("dwmapi.dll")]
        private static extern int DwmGetWindowAttribute(IntPtr hwnd, int dwAttribute, out int pvAttribute, int cbAttribute);

        [DllImport("dwmapi.dll")]
        private static extern int DwmGetWindowAttribute(IntPtr hwnd, int dwAttribute, out RECT pvAttribute, int cbAttribute);

        [DllImport("dwmapi.dll")]
        private static extern int DwmGetCompositionTimingInfo(IntPtr hwnd, ref DWM_TIMING_INFO pTimingInfo);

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

        public static IntPtr FindVisibleMainWindow(int pid)
        {
            IntPtr best = IntPtr.Zero;
            long bestScore = long.MinValue;

            EnumWindows((hWnd, lParam) =>
            {
                uint winPid;
                GetWindowThreadProcessId(hWnd, out winPid);
                if ((int)winPid != pid) return true;
                if (!IsWindowVisible(hWnd) || IsIconic(hWnd) || IsCloaked(hWnd)) return true;

                long ex = GetExStyle(hWnd);
                if ((ex & WS_EX_NOACTIVATE) != 0 || (ex & WS_EX_TRANSPARENT) != 0) return true;
                if (IsSystemOverlayClass(hWnd)) return true;

                RECT r;
                if (!GetWindowRect(hWnd, out r) || r.Width < 64 || r.Height < 64) return true;

                long area = (long)r.Width * (long)r.Height;
                bool isOwned = GetWindow(hWnd, GW_OWNER) != IntPtr.Zero;
                bool isTool = (ex & WS_EX_TOOLWINDOW) != 0;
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

        public static void BringToForeground(IntPtr hWnd, int targetPid, bool keepTopMost)
        {
            if (hWnd == IntPtr.Zero) return;
            if (IsIconic(hWnd)) ShowWindow(hWnd, SW_RESTORE);
            AllowSetForegroundWindow(targetPid);
            SetWindowPos(hWnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
            if (!keepTopMost)
            {
                SetWindowPos(hWnd, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
            }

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

        public static void ClearTopMost(IntPtr hWnd)
        {
            if (hWnd != IntPtr.Zero)
            {
                SetWindowPos(hWnd, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }

        public static bool SendClose(IntPtr hWnd)
        {
            if (hWnd == IntPtr.Zero) return false;
            return PostMessageW(hWnd, WM_CLOSE, IntPtr.Zero, IntPtr.Zero);
        }

        private static bool TryReadDwmTiming(out DWM_TIMING_INFO info)
        {
            info = new DWM_TIMING_INFO { cbSize = (uint)Marshal.SizeOf<DWM_TIMING_INFO>() };
            int hr = DwmGetCompositionTimingInfo(IntPtr.Zero, ref info);
            return hr == 0;
        }

        public static MemoryMetrics ReadMemoryMetrics(int pid)
        {
            var result = new MemoryMetrics();
            IntPtr h = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid);
            if (h == IntPtr.Zero) h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
            if (h == IntPtr.Zero) return result;
            try
            {
                var ex2 = new PROCESS_MEMORY_COUNTERS_EX2 { cb = (uint)Marshal.SizeOf<PROCESS_MEMORY_COUNTERS_EX2>() };
                if (GetProcessMemoryInfo(h, out ex2, ex2.cb))
                {
                    result.Ok = true;
                    result.UsedEx2 = true;
                    result.PrivateWorkingSetBytes = ex2.PrivateWorkingSetSize.ToUInt64();
                    result.WorkingSetBytes = ex2.WorkingSetSize.ToUInt64();
                    result.CommitBytes = ex2.PrivateUsage.ToUInt64();
                }
            }
            finally
            {
                CloseHandle(h);
            }
            return result;
        }

        private static double ReadPwsMiB(int pid)
        {
            MemoryMetrics m = ReadMemoryMetrics(pid);
            return m.Ok ? Math.Round(m.PrivateWorkingSetBytes / 1048576.0, 2) : 0.0;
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

        private static double Percentile(List<double> values, double pct)
        {
            if (values == null || values.Count == 0) return 0.0;
            var copy = new List<double>(values);
            copy.Sort();
            double idx = (pct / 100.0) * (copy.Count - 1);
            int lo = (int)Math.Floor(idx);
            int hi = (int)Math.Ceiling(idx);
            if (lo == hi) return Math.Round(copy[lo], 2);
            double frac = idx - lo;
            return Math.Round(copy[lo] + (copy[hi] - copy[lo]) * frac, 2);
        }

        private static void WaitUntilMs(Stopwatch sw, double targetMs)
        {
            while (true)
            {
                double rem = targetMs - sw.Elapsed.TotalMilliseconds;
                if (rem <= 0.0) break;
                if (rem > 2.0) Thread.Sleep(1);
                else Thread.SpinWait(60);
            }
        }

        private static uint SendMouseAbsolute(int screenX, int screenY, uint extraFlags, out int lastErr)
        {
            int vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
            int vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
            int vw = Math.Max(1, GetSystemMetrics(SM_CXVIRTUALSCREEN));
            int vh = Math.Max(1, GetSystemMetrics(SM_CYVIRTUALSCREEN));

            int normX = (int)Math.Round(((screenX - vx) * 65535.0) / Math.Max(1, vw - 1));
            int normY = (int)Math.Round(((screenY - vy) * 65535.0) / Math.Max(1, vh - 1));

            var inp = new INPUT[1];
            inp[0].type = INPUT_MOUSE;
            inp[0].u.mi = new MOUSEINPUT
            {
                dx = normX,
                dy = normY,
                mouseData = 0,
                dwFlags = MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK | extraFlags,
                time = 0,
                dwExtraInfo = UIntPtr.Zero
            };
            uint sent = SendInput(1, inp, Marshal.SizeOf<INPUT>());
            lastErr = sent == 0 ? Marshal.GetLastWin32Error() : 0;
            return sent;
        }

        private static DragBenchmarkResult RunModalEnterSizeMovePaintSweep(
            IntPtr hWnd, int pid, int stepsPerLeg, int durationPerLegMs, int signedDelta, int sendInputErr)
        {
            var res = new DragBenchmarkResult
            {
                Engaged = true,
                Mode = string.Format("WM_ENTERSIZEMOVE+SyncPaint (SendInput blocked err={0})", sendInputErr),
                SendInputError = sendInputErr,
                HitName = "WM_ENTERSIZEMOVE",
                HitCode = (int)WM_ENTERSIZEMOVE,
                RequestedSteps = stepsPerLeg * 2,
                Notes = ""
            };

            RECT wr0;
            if (!GetWindowRect(hWnd, out wr0))
            {
                res.Engaged = false;
                res.Notes = "GetWindowRect failed.";
                return res;
            }
            res.StartWidth = wr0.Width;
            res.StartHeight = wr0.Height;
            int minW = wr0.Width;
            int maxW = wr0.Width;

            res.PrivateWsBeforeMiB = ReadPwsMiB(pid);
            double peakPws = res.PrivateWsBeforeMiB;

            DWM_TIMING_INFO dwmBefore, dwmAfter;
            bool haveDwmBefore = TryReadDwmTiming(out dwmBefore);
            if (haveDwmBefore && dwmBefore.rateRefresh.uiDenominator > 0)
            {
                res.DwmRefreshHz = Math.Round((double)dwmBefore.rateRefresh.uiNumerator / dwmBefore.rateRefresh.uiDenominator, 2);
            }

            int totalSteps = stepsPerLeg * 2;
            var resizeMsList = new List<double>(totalSteps);
            var paintMsList = new List<double>(totalSteps);
            var frameMsList = new List<double>(totalSteps);

            double stepBudgetMs = (double)durationPerLegMs / Math.Max(1, stepsPerLeg);
            var totalSw = new Stopwatch();
            var stepSw = new Stopwatch();
            CpuTimes cpuBefore = ReadProcessCpuTimes(pid);

            timeBeginPeriod(1);
            try
            {
                // Enter GPUI's real WM_ENTERSIZEMOVE state (starts GPUI's resize WM_TIMER)
                IntPtr unused;
                SendMessageTimeoutW(hWnd, WM_ENTERSIZEMOVE, IntPtr.Zero, IntPtr.Zero, SMTO_ABORTIFHUNG, 500, out unused);

                totalSw.Start();
                for (int i = 1; i <= totalSteps; i++)
                {
                    double frac = i <= stepsPerLeg
                        ? (double)i / stepsPerLeg
                        : Math.Max(0.0, 1.0 - ((double)(i - stepsPerLeg) / stepsPerLeg));

                    int newW = wr0.Width + (int)Math.Round(signedDelta * frac);
                    int newH = wr0.Height + (int)Math.Round((signedDelta * 0.35) * frac);

                    stepSw.Restart();
                    SetWindowPos(hWnd, IntPtr.Zero, 0, 0, newW, newH, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
                    double resizeMs = stepSw.Elapsed.TotalMilliseconds;

                    // Force synchronous WM_PAINT -> GPUI draw_window -> D3D11 Present
                    stepSw.Restart();
                    RedrawWindow(hWnd, IntPtr.Zero, IntPtr.Zero, RDW_INVALIDATE | RDW_UPDATENOW);
                    double paintMs = stepSw.Elapsed.TotalMilliseconds;

                    resizeMsList.Add(resizeMs);
                    paintMsList.Add(paintMs);
                    frameMsList.Add(resizeMs + paintMs);

                    if (newW < minW) minW = newW;
                    if (newW > maxW) maxW = newW;

                    if ((i % 10) == 0)
                    {
                        double pws = ReadPwsMiB(pid);
                        if (pws > peakPws) peakPws = pws;
                    }

                    WaitUntilMs(totalSw, i * stepBudgetMs);
                }
                totalSw.Stop();

                SendMessageTimeoutW(hWnd, WM_EXITSIZEMOVE, IntPtr.Zero, IntPtr.Zero, SMTO_ABORTIFHUNG, 500, out unused);
            }
            finally
            {
                timeEndPeriod(1);
            }

            CpuTimes cpuAfter = ReadProcessCpuTimes(pid);
            bool haveDwmAfter = TryReadDwmTiming(out dwmAfter);

            SetWindowPos(hWnd, IntPtr.Zero, 0, 0, wr0.Width, wr0.Height, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
            RedrawWindow(hWnd, IntPtr.Zero, IntPtr.Zero, RDW_INVALIDATE | RDW_UPDATENOW);
            Thread.Sleep(250);

            res.PrivateWsAfterMiB = ReadPwsMiB(pid);
            res.PrivateWsPeakMiB = Math.Max(peakPws, res.PrivateWsAfterMiB);

            RECT wrEnd;
            if (GetWindowRect(hWnd, out wrEnd)) res.EndWidth = wrEnd.Width;
            res.MinWidth = minW;
            res.MaxWidth = maxW;
            res.WidthRangePx = maxW - minW;
            res.ObservedSizeCommits = totalSteps;
            res.DragElapsedMs = Math.Round(totalSw.Elapsed.TotalMilliseconds, 1);
            res.SizeCommitHz = res.DragElapsedMs > 0 ? Math.Round((totalSteps * 1000.0) / res.DragElapsedMs, 1) : 0.0;

            double sumR = 0, sumP = 0, sumF = 0, maxF = 0;
            for (int i = 0; i < frameMsList.Count; i++)
            {
                sumR += resizeMsList[i];
                sumP += paintMsList[i];
                sumF += frameMsList[i];
                if (frameMsList[i] > maxF) maxF = frameMsList[i];
            }
            res.AvgResizeMs = frameMsList.Count > 0 ? Math.Round(sumR / frameMsList.Count, 2) : 0.0;
            res.AvgPaintMs = frameMsList.Count > 0 ? Math.Round(sumP / frameMsList.Count, 2) : 0.0;
            res.AvgCommitGapMs = frameMsList.Count > 0 ? Math.Round(sumF / frameMsList.Count, 2) : 0.0;
            res.P50CommitGapMs = Percentile(frameMsList, 50.0);
            res.P95CommitGapMs = Percentile(frameMsList, 95.0);
            res.P95FrameMs = res.P95CommitGapMs;
            res.MaxFreezeGapMs = Math.Round(maxF, 2);
            res.MaxFrameMs = res.MaxFreezeGapMs;

            if (haveDwmBefore && haveDwmAfter)
            {
                res.DwmFramesCompleteDelta = (long)(dwmAfter.cFramesComplete - dwmBefore.cFramesComplete);
                res.DwmFramesDroppedDelta = (long)(dwmAfter.cFramesDropped - dwmBefore.cFramesDropped);
            }

            if (cpuBefore.Ok && cpuAfter.Ok && res.DragElapsedMs > 0)
            {
                double cpuMs = (cpuAfter.Total100Ns - cpuBefore.Total100Ns) / 10000.0;
                int cores = Math.Max(1, Environment.ProcessorCount);
                res.CpuMs = Math.Round(cpuMs, 1);
                res.CpuPctSingleCore = Math.Round((cpuMs / res.DragElapsedMs) * 100.0, 2);
                res.CpuPctTotalMachine = Math.Round((cpuMs / (res.DragElapsedMs * cores)) * 100.0, 2);
            }

            res.Notes = string.Format(
                "SendInput blocked by desktop session (Win32 err={0}); ran real WM_ENTERSIZEMOVE + SetWindowPos + synchronous WM_PAINT sweep (avg resize={1}ms, avg paint={2}ms, p95 frame={3}ms, max={4}ms).",
                sendInputErr, res.AvgResizeMs, res.AvgPaintMs, res.P95FrameMs, res.MaxFrameMs);
            return res;
        }

        public static BorderProbeResult ProbeRightBorderHit(IntPtr hWnd)
        {
            var res = new BorderProbeResult { Found = false, HitName = "NONE" };
            RECT wr;
            if (!GetWindowRect(hWnd, out wr)) return res;
            RECT ext;
            int hr = DwmGetWindowAttribute(hWnd, DWMWA_EXTENDED_FRAME_BOUNDS, out ext, Marshal.SizeOf<RECT>());
            if (hr != 0 || ext.Width <= 0 || ext.Height <= 0) ext = wr;

            int midY = (ext.Top + ext.Bottom) / 2;
            // Probe right edge around ext.Right and wr.Right for HTRIGHT (11)
            int[] xs = new int[] {
                ext.Right - 1, ext.Right - 2, ext.Right, ext.Right - 3, ext.Right + 1,
                ext.Right - 4, ext.Right + 2, ext.Right - 5, wr.Right - 1, wr.Right - 2, wr.Right - 4
            };
            foreach (int sx in xs)
            {
                IntPtr lp = new IntPtr((midY << 16) | (sx & 0xFFFF));
                IntPtr hitPtr;
                if (SendMessageTimeoutW(hWnd, WM_NCHITTEST, IntPtr.Zero, lp, SMTO_ABORTIFHUNG, 500, out hitPtr) != IntPtr.Zero)
                {
                    int hit = hitPtr.ToInt32();
                    if (hit == HTRIGHT)
                    {
                        res.Found = true;
                        res.ScreenX = sx;
                        res.ScreenY = midY;
                        res.HitCode = hit;
                        res.HitName = "HTRIGHT";
                        return res;
                    }
                }
            }

            // Fallback: probe bottom-right corner for HTBOTTOMRIGHT (17)
            for (int dy = -6; dy <= 4; dy++)
            {
                for (int dx = -6; dx <= 4; dx++)
                {
                    int sx = ext.Right + dx;
                    int sy = ext.Bottom + dy;
                    IntPtr lp = new IntPtr((sy << 16) | (sx & 0xFFFF));
                    IntPtr hitPtr;
                    if (SendMessageTimeoutW(hWnd, WM_NCHITTEST, IntPtr.Zero, lp, SMTO_ABORTIFHUNG, 500, out hitPtr) != IntPtr.Zero)
                    {
                        int hit = hitPtr.ToInt32();
                        if (hit == HTBOTTOMRIGHT)
                        {
                            res.Found = true;
                            res.ScreenX = sx;
                            res.ScreenY = sy;
                            res.HitCode = hit;
                            res.HitName = "HTBOTTOMRIGHT";
                            return res;
                        }
                    }
                }
            }

            return res;
        }

        public static DragBenchmarkResult RunMouseBorderDragTest(
            IntPtr hWnd, int pid, int stepsPerLeg, int durationPerLegMs, int deltaPx)
        {
            var res = new DragBenchmarkResult
            {
                Engaged = false,
                RequestedSteps = stepsPerLeg * 2,
                Notes = ""
            };

            POINT savedCursor;
            bool haveSavedCursor = GetCursorPos(out savedCursor);

            // Ensure window sits on-screen with room to grow/shrink horizontally without clamping at monitor edge
            RECT wr0;
            if (!GetWindowRect(hWnd, out wr0))
            {
                res.Notes = "GetWindowRect failed before drag.";
                return res;
            }
            int vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
            int vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
            int leftTarget = Math.Max(vx + 60, Math.Min(wr0.Left, vx + vw - wr0.Width - Math.Abs(deltaPx) - 120));
            if (leftTarget != wr0.Left)
            {
                SetWindowPos(hWnd, IntPtr.Zero, leftTarget, Math.Max(40, wr0.Top), 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_SHOWWINDOW);
                Thread.Sleep(120);
                GetWindowRect(hWnd, out wr0);
            }

            BringToForeground(hWnd, pid, true);
            Thread.Sleep(200);

            BorderProbeResult probe = ProbeRightBorderHit(hWnd);
            res.HitCode = probe.HitCode;
            res.HitName = probe.HitName;
            if (!probe.Found)
            {
                ClearTopMost(hWnd);
                res.Notes = "WM_NCHITTEST did not return HTRIGHT/HTBOTTOMRIGHT on border.";
                return res;
            }

            res.StartWidth = wr0.Width;
            res.StartHeight = wr0.Height;
            res.MinWidth = wr0.Width;
            res.MaxWidth = wr0.Width;

            // Choose drag direction: shrink if near right screen edge, else expand
            int direction = (probe.ScreenX + deltaPx + 40 < vx + vw) ? 1 : -1;
            int signedDelta = deltaPx * direction;

            res.PrivateWsBeforeMiB = ReadPwsMiB(pid);
            double peakPws = res.PrivateWsBeforeMiB;

            DWM_TIMING_INFO dwmBefore, dwmAfter;
            bool haveDwmBefore = TryReadDwmTiming(out dwmBefore);
            if (haveDwmBefore && dwmBefore.rateRefresh.uiDenominator > 0)
            {
                res.DwmRefreshHz = Math.Round((double)dwmBefore.rateRefresh.uiNumerator / dwmBefore.rateRefresh.uiDenominator, 2);
            }

            var commitTimesMs = new List<double>(256);
            int minW = wr0.Width;
            int maxW = wr0.Width;
            int stopWatcher = 0;
            var dragSw = new Stopwatch();

            var watcher = new Thread(() =>
            {
                int lastW = wr0.Width;
                int lastH = wr0.Height;
                int iter = 0;
                while (Volatile.Read(ref stopWatcher) == 0)
                {
                    RECT cur;
                    if (GetWindowRect(hWnd, out cur))
                    {
                        if (cur.Width != lastW || cur.Height != lastH)
                        {
                            commitTimesMs.Add(dragSw.Elapsed.TotalMilliseconds);
                            lastW = cur.Width;
                            lastH = cur.Height;
                            if (cur.Width < minW) minW = cur.Width;
                            if (cur.Width > maxW) maxW = cur.Width;
                        }
                    }
                    if ((iter++ % 8) == 0)
                    {
                        double pws = ReadPwsMiB(pid);
                        if (pws > peakPws) peakPws = pws;
                    }
                    Thread.Sleep(2);
                }
            });
            watcher.IsBackground = true;

            // Check up front if SendInput is permitted in this desktop session
            int probeSendErr;
            uint probeSend = SendMouseAbsolute(probe.ScreenX, probe.ScreenY, 0, out probeSendErr);
            if (probeSend == 0)
            {
                ClearTopMost(hWnd);
                if (haveSavedCursor) SetCursorPos(savedCursor.X, savedCursor.Y);
                return RunModalEnterSizeMovePaintSweep(hWnd, pid, stepsPerLeg, durationPerLegMs, signedDelta, probeSendErr);
            }

            res.Mode = "RealMouseSendInput";
            CpuTimes cpuBefore = ReadProcessCpuTimes(pid);
            timeBeginPeriod(1);
            bool mouseDown = false;
            try
            {
                // Move cursor onto verified HTRIGHT/HTBOTTOMRIGHT pixel, pause briefly, press left button
                int ignoreErr;
                SetCursorPos(probe.ScreenX, probe.ScreenY);
                Thread.Sleep(40);

                dragSw.Start();
                watcher.Start();

                SendMouseAbsolute(probe.ScreenX, probe.ScreenY, MOUSEEVENTF_LEFTDOWN, out ignoreErr);
                mouseDown = true;
                Thread.Sleep(25);

                double stepMs = (double)durationPerLegMs / stepsPerLeg;
                // Leg 1: sweep out by signedDelta
                for (int i = 1; i <= stepsPerLeg; i++)
                {
                    double frac = (double)i / stepsPerLeg;
                    int nx = probe.ScreenX + (int)Math.Round(signedDelta * frac);
                    int ny = probe.HitCode == HTBOTTOMRIGHT
                        ? probe.ScreenY + (int)Math.Round((signedDelta * 0.45) * frac)
                        : probe.ScreenY;
                    SendMouseAbsolute(nx, ny, 0, out ignoreErr);
                    WaitUntilMs(dragSw, 25.0 + i * stepMs);
                }

                // Leg 2: sweep smoothly back to origin
                double leg2BaseMs = dragSw.Elapsed.TotalMilliseconds;
                for (int i = 1; i <= stepsPerLeg; i++)
                {
                    double frac = 1.0 - ((double)i / stepsPerLeg);
                    int nx = probe.ScreenX + (int)Math.Round(signedDelta * frac);
                    int ny = probe.HitCode == HTBOTTOMRIGHT
                        ? probe.ScreenY + (int)Math.Round((signedDelta * 0.45) * frac)
                        : probe.ScreenY;
                    SendMouseAbsolute(nx, ny, 0, out ignoreErr);
                    WaitUntilMs(dragSw, leg2BaseMs + i * stepMs);
                }

                SendMouseAbsolute(probe.ScreenX, probe.ScreenY, MOUSEEVENTF_LEFTUP, out ignoreErr);
                mouseDown = false;
                Thread.Sleep(60);
                dragSw.Stop();
            }
            finally
            {
                if (mouseDown)
                {
                    int ignoreErr;
                    try { SendMouseAbsolute(probe.ScreenX, probe.ScreenY, MOUSEEVENTF_LEFTUP, out ignoreErr); } catch { }
                }
                Volatile.Write(ref stopWatcher, 1);
                if (watcher.IsAlive) watcher.Join(500);
                timeEndPeriod(1);
                ClearTopMost(hWnd);
                if (haveSavedCursor) SetCursorPos(savedCursor.X, savedCursor.Y);
            }

            CpuTimes cpuAfter = ReadProcessCpuTimes(pid);
            bool haveDwmAfter = TryReadDwmTiming(out dwmAfter);

            // Brief settle for post-drag PrivateWS
            Thread.Sleep(300);
            res.PrivateWsAfterMiB = ReadPwsMiB(pid);
            res.PrivateWsPeakMiB = Math.Max(peakPws, res.PrivateWsAfterMiB);

            RECT wrEnd;
            if (GetWindowRect(hWnd, out wrEnd))
            {
                res.EndWidth = wrEnd.Width;
            }
            res.MinWidth = minW;
            res.MaxWidth = maxW;
            res.WidthRangePx = maxW - minW;
            res.Engaged = res.WidthRangePx >= 50;
            res.DragElapsedMs = Math.Round(dragSw.Elapsed.TotalMilliseconds, 1);
            res.ObservedSizeCommits = commitTimesMs.Count;
            res.SizeCommitHz = res.DragElapsedMs > 0
                ? Math.Round((commitTimesMs.Count * 1000.0) / res.DragElapsedMs, 1)
                : 0.0;

            if (commitTimesMs.Count >= 2)
            {
                var gaps = new List<double>(commitTimesMs.Count - 1);
                double sum = 0.0;
                double maxGap = 0.0;
                for (int i = 1; i < commitTimesMs.Count; i++)
                {
                    double g = commitTimesMs[i] - commitTimesMs[i - 1];
                    gaps.Add(g);
                    sum += g;
                    if (g > maxGap) maxGap = g;
                }
                res.AvgCommitGapMs = Math.Round(sum / gaps.Count, 2);
                res.P50CommitGapMs = Percentile(gaps, 50.0);
                res.P95CommitGapMs = Percentile(gaps, 95.0);
                res.MaxFreezeGapMs = Math.Round(maxGap, 2);
            }

            if (haveDwmBefore && haveDwmAfter)
            {
                res.DwmFramesCompleteDelta = (long)(dwmAfter.cFramesComplete - dwmBefore.cFramesComplete);
                res.DwmFramesDroppedDelta = (long)(dwmAfter.cFramesDropped - dwmBefore.cFramesDropped);
            }

            if (cpuBefore.Ok && cpuAfter.Ok && res.DragElapsedMs > 0)
            {
                double cpuMs = (cpuAfter.Total100Ns - cpuBefore.Total100Ns) / 10000.0;
                int cores = Math.Max(1, Environment.ProcessorCount);
                res.CpuMs = Math.Round(cpuMs, 1);
                res.CpuPctSingleCore = Math.Round((cpuMs / res.DragElapsedMs) * 100.0, 2);
                res.CpuPctTotalMachine = Math.Round((cpuMs / (res.DragElapsedMs * cores)) * 100.0, 2);
            }

            res.Notes = res.Engaged
                ? string.Format("Real {0} border drag engaged ({1}px width sweep).", probe.HitName, res.WidthRangePx)
                : string.Format("Drag did not resize window (range={0}px, hit={1}).", res.WidthRangePx, probe.HitName);

            return res;
        }

        public static SetWindowPosBenchmarkResult RunSetWindowPosSweepTest(
            IntPtr hWnd, int pid, int steps, int targetHz, int deltaPx)
        {
            var res = new SetWindowPosBenchmarkResult
            {
                Steps = steps,
                TargetHz = targetHz
            };

            RECT wr0;
            GetWindowRect(hWnd, out wr0);
            res.StartWidth = wr0.Width;
            res.StartHeight = wr0.Height;
            int minW = wr0.Width;
            int maxW = wr0.Width;

            res.PrivateWsBeforeMiB = ReadPwsMiB(pid);
            double peakPws = res.PrivateWsBeforeMiB;

            DWM_TIMING_INFO dwmBefore, dwmAfter;
            bool haveDwmBefore = TryReadDwmTiming(out dwmBefore);
            CpuTimes cpuBefore = ReadProcessCpuTimes(pid);

            var callTimes = new List<double>(steps);
            double frameBudgetMs = 1000.0 / Math.Max(1, targetHz);
            var totalSw = new Stopwatch();
            var callSw = new Stopwatch();

            int half = Math.Max(1, steps / 2);

            timeBeginPeriod(1);
            try
            {
                totalSw.Start();
                for (int i = 0; i < steps; i++)
                {
                    double frac = i < half
                        ? (double)(i + 1) / half
                        : Math.Max(0.0, 1.0 - (double)(i + 1 - half) / Math.Max(1, steps - half));

                    int newW = wr0.Width + (int)Math.Round(deltaPx * frac);
                    int newH = wr0.Height + (int)Math.Round((deltaPx * 0.4) * frac);

                    callSw.Restart();
                    SetWindowPos(hWnd, IntPtr.Zero, 0, 0, newW, newH, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
                    callSw.Stop();

                    callTimes.Add(callSw.Elapsed.TotalMilliseconds);
                    if (newW < minW) minW = newW;
                    if (newW > maxW) maxW = newW;

                    if ((i % 10) == 0)
                    {
                        double pws = ReadPwsMiB(pid);
                        if (pws > peakPws) peakPws = pws;
                    }

                    // Pace cleanly to TargetHz without distorting callSw (which already stopped)
                    WaitUntilMs(totalSw, (i + 1) * frameBudgetMs);
                }
                totalSw.Stop();
            }
            finally
            {
                timeEndPeriod(1);
            }

            CpuTimes cpuAfter = ReadProcessCpuTimes(pid);
            bool haveDwmAfter = TryReadDwmTiming(out dwmAfter);

            // Restore original geometry cleanly
            SetWindowPos(hWnd, IntPtr.Zero, 0, 0, wr0.Width, wr0.Height, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
            Thread.Sleep(250);

            res.PrivateWsAfterMiB = ReadPwsMiB(pid);
            res.PrivateWsPeakMiB = Math.Max(peakPws, res.PrivateWsAfterMiB);
            res.MinWidth = minW;
            res.MaxWidth = maxW;
            RECT wrEnd;
            if (GetWindowRect(hWnd, out wrEnd)) res.EndWidth = wrEnd.Width;

            res.TotalElapsedMs = Math.Round(totalSw.Elapsed.TotalMilliseconds, 1);
            res.EffectiveHz = res.TotalElapsedMs > 0
                ? Math.Round((steps * 1000.0) / res.TotalElapsedMs, 1)
                : 0.0;

            double sum = 0.0;
            double maxMs = 0.0;
            foreach (double v in callTimes)
            {
                sum += v;
                if (v > maxMs) maxMs = v;
            }
            res.AvgCallMs = callTimes.Count > 0 ? Math.Round(sum / callTimes.Count, 2) : 0.0;
            res.P50CallMs = Percentile(callTimes, 50.0);
            res.P95CallMs = Percentile(callTimes, 95.0);
            res.MaxCallMs = Math.Round(maxMs, 2);

            if (haveDwmBefore && haveDwmAfter)
            {
                res.DwmFramesCompleteDelta = (long)(dwmAfter.cFramesComplete - dwmBefore.cFramesComplete);
                res.DwmFramesDroppedDelta = (long)(dwmAfter.cFramesDropped - dwmBefore.cFramesDropped);
            }

            if (cpuBefore.Ok && cpuAfter.Ok && res.TotalElapsedMs > 0)
            {
                double cpuMs = (cpuAfter.Total100Ns - cpuBefore.Total100Ns) / 10000.0;
                int cores = Math.Max(1, Environment.ProcessorCount);
                res.CpuMs = Math.Round(cpuMs, 1);
                res.CpuPctSingleCore = Math.Round((cpuMs / res.TotalElapsedMs) * 100.0, 2);
                res.CpuPctTotalMachine = Math.Round((cpuMs / (res.TotalElapsedMs * cores)) * 100.0, 2);
            }

            return res;
        }

        public static ModalCadenceResult RunModalNoRedrawSweepTest(
            IntPtr hWnd, int pid, int steps, int targetHz, int deltaPx)
        {
            var res = new ModalCadenceResult
            {
                Steps = steps,
                TargetHz = targetHz
            };

            RECT wr0;
            GetWindowRect(hWnd, out wr0);
            res.StartWidth = wr0.Width;
            res.StartHeight = wr0.Height;
            int minW = wr0.Width;
            int maxW = wr0.Width;

            res.PrivateWsBeforeMiB = ReadPwsMiB(pid);
            double peakPws = res.PrivateWsBeforeMiB;

            DWM_TIMING_INFO dwmBefore, dwmAfter;
            bool haveDwmBefore = TryReadDwmTiming(out dwmBefore);
            if (haveDwmBefore && dwmBefore.rateRefresh.uiDenominator > 0)
            {
                res.DwmRefreshHz = Math.Round((double)dwmBefore.rateRefresh.uiNumerator / dwmBefore.rateRefresh.uiDenominator, 2);
            }

            CpuTimes cpuBefore = ReadProcessCpuTimes(pid);
            var callTimes = new List<double>(steps);
            double frameBudgetMs = 1000.0 / Math.Max(1, targetHz);
            var totalSw = new Stopwatch();
            var callSw = new Stopwatch();
            int half = Math.Max(1, steps / 2);

            timeBeginPeriod(1);
            try
            {
                IntPtr unused;
                SendMessageTimeoutW(hWnd, WM_ENTERSIZEMOVE, IntPtr.Zero, IntPtr.Zero, SMTO_ABORTIFHUNG, 500, out unused);

                totalSw.Start();
                for (int i = 0; i < steps; i++)
                {
                    double frac = i < half
                        ? (double)(i + 1) / half
                        : Math.Max(0.0, 1.0 - (double)(i + 1 - half) / Math.Max(1, steps - half));

                    int newW = wr0.Width + (int)Math.Round(deltaPx * frac);
                    int newH = wr0.Height + (int)Math.Round((deltaPx * 0.35) * frac);

                    callSw.Restart();
                    SetWindowPos(hWnd, IntPtr.Zero, 0, 0, newW, newH, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
                    callSw.Stop();

                    callTimes.Add(callSw.Elapsed.TotalMilliseconds);
                    if (newW < minW) minW = newW;
                    if (newW > maxW) maxW = newW;

                    if ((i % 12) == 0)
                    {
                        double pws = ReadPwsMiB(pid);
                        if (pws > peakPws) peakPws = pws;
                    }

                    WaitUntilMs(totalSw, (i + 1) * frameBudgetMs);
                }
                totalSw.Stop();

                SendMessageTimeoutW(hWnd, WM_EXITSIZEMOVE, IntPtr.Zero, IntPtr.Zero, SMTO_ABORTIFHUNG, 500, out unused);
            }
            finally
            {
                timeEndPeriod(1);
            }

            CpuTimes cpuAfter = ReadProcessCpuTimes(pid);
            bool haveDwmAfter = TryReadDwmTiming(out dwmAfter);

            // Restore initial geometry cleanly and verify settled post-exit idle CPU over 1.0s
            SetWindowPos(hWnd, IntPtr.Zero, 0, 0, wr0.Width, wr0.Height, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
            Thread.Sleep(350);

            res.PrivateWsAfterMiB = ReadPwsMiB(pid);
            res.PrivateWsPeakMiB = Math.Max(peakPws, res.PrivateWsAfterMiB);
            res.MinWidth = minW;
            res.MaxWidth = maxW;
            RECT wrEnd;
            if (GetWindowRect(hWnd, out wrEnd)) res.EndWidth = wrEnd.Width;

            // Measure 1.0s post-exit idle CPU to catch any leaked WM_TIMER / animation loop
            CpuTimes idle0 = ReadProcessCpuTimes(pid);
            var idleSw = Stopwatch.StartNew();
            Thread.Sleep(1000);
            idleSw.Stop();
            CpuTimes idle1 = ReadProcessCpuTimes(pid);
            if (idle0.Ok && idle1.Ok && idleSw.Elapsed.TotalMilliseconds > 0)
            {
                double idleCpuMs = (idle1.Total100Ns - idle0.Total100Ns) / 10000.0;
                res.PostExitIdleCpuPct1Core = Math.Round((idleCpuMs / idleSw.Elapsed.TotalMilliseconds) * 100.0, 2);
            }

            res.TotalElapsedMs = Math.Round(totalSw.Elapsed.TotalMilliseconds, 1);
            res.EffectiveHz = res.TotalElapsedMs > 0
                ? Math.Round((steps * 1000.0) / res.TotalElapsedMs, 1)
                : 0.0;

            double sum = 0.0;
            double maxMs = 0.0;
            int fastCoalesced = 0;
            int medResize = 0;
            int syncPaint = 0;
            foreach (double v in callTimes)
            {
                sum += v;
                if (v > maxMs) maxMs = v;
                if (v < 0.5) fastCoalesced++;
                else if (v < 3.0) medResize++;
                else syncPaint++;
            }

            res.AvgCallMs = callTimes.Count > 0 ? Math.Round(sum / callTimes.Count, 2) : 0.0;
            res.P50CallMs = Percentile(callTimes, 50.0);
            res.P95CallMs = Percentile(callTimes, 95.0);
            res.MaxCallMs = Math.Round(maxMs, 2);
            res.CoalescedFastCalls = fastCoalesced;
            res.MediumResizeCalls = medResize;
            res.SyncPaintCalls = syncPaint;
            res.CoalescedPct = callTimes.Count > 0 ? Math.Round((fastCoalesced * 100.0) / callTimes.Count, 1) : 0.0;
            res.SyncPaintHz = res.TotalElapsedMs > 0 ? Math.Round((syncPaint * 1000.0) / res.TotalElapsedMs, 1) : 0.0;

            if (haveDwmBefore && haveDwmAfter)
            {
                res.DwmFramesDisplayedDelta = (long)(dwmAfter.cFramesDisplayed - dwmBefore.cFramesDisplayed);
                res.DwmFramesAvailableDelta = (long)(dwmAfter.cFramesAvailable - dwmBefore.cFramesAvailable);
            }

            if (cpuBefore.Ok && cpuAfter.Ok && res.TotalElapsedMs > 0)
            {
                double cpuMs = (cpuAfter.Total100Ns - cpuBefore.Total100Ns) / 10000.0;
                int cores = Math.Max(1, Environment.ProcessorCount);
                res.CpuMs = Math.Round(cpuMs, 1);
                res.CpuPctSingleCore = Math.Round((cpuMs / res.TotalElapsedMs) * 100.0, 2);
                res.CpuPctTotalMachine = Math.Round((cpuMs / (res.TotalElapsedMs * cores)) * 100.0, 2);
            }

            return res;
        }
    }
}
"@
}

[NorelTools.ResizeBench.Win32]::EnablePerMonitorDpiV2()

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
    if (Test-Path -LiteralPath $PathOrName -PathType Leaf) {
        return (Resolve-Path -LiteralPath $PathOrName).Path
    }
    throw "Executable not found: $PathOrName"
}

function Get-BackendLabel {
    param([string]$ExeFullPath)
    $base = [System.IO.Path]::GetFileNameWithoutExtension($ExeFullPath)
    if ($base -match 'gpui-pre') { return "gpui-pre" }
    if ($base -match 'gpui-fast') { return "gpui-fast" }
    return $base
}

function Start-TargetWindow {
    param(
        [string]$ResolvedExe,
        [string[]]$CliArgs,
        [int]$TimeoutSec,
        [int]$WarmupSec,
        [bool]$DisableDirectComp
    )
    $psi = [System.Diagnostics.ProcessStartInfo]::new()
    $psi.FileName = $ResolvedExe
    $psi.UseShellExecute = $false
    $psi.WorkingDirectory = (Get-Location).Path
    if ($DisableDirectComp) {
        $psi.Environment["GPUI_DISABLE_DIRECT_COMPOSITION"] = "1"
    } else {
        [void]$psi.Environment.Remove("GPUI_DISABLE_DIRECT_COMPOSITION")
    }
    foreach ($a in $CliArgs) {
        if ($null -ne $a) { $psi.ArgumentList.Add($a) }
    }

    $proc = [System.Diagnostics.Process]::new()
    $proc.StartInfo = $psi
    if (-not $proc.Start()) { throw "Failed to launch: $ResolvedExe" }
    $pidVal = $proc.Id
    $createTicks = [NorelTools.ResizeBench.Win32]::GetProcessCreateTimeTicks($pidVal)

    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $hwnd = [IntPtr]::Zero
    while ($sw.ElapsedMilliseconds -lt ($TimeoutSec * 1000)) {
        if ($proc.HasExited) {
            throw "Process exited prematurely (PID=$pidVal, ExitCode=$($proc.ExitCode))."
        }
        $found = [NorelTools.ResizeBench.Win32]::FindVisibleMainWindow($pidVal)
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

    [NorelTools.ResizeBench.Win32]::BringToForeground($hwnd, $pidVal, $false)
    if ($WarmupSec -gt 0) {
        $wsw = [System.Diagnostics.Stopwatch]::StartNew()
        while ($wsw.ElapsedMilliseconds -lt ($WarmupSec * 1000)) {
            if ($proc.HasExited) { throw "Process exited during warmup (PID=$pidVal)." }
            [System.Threading.Thread]::Sleep(150)
        }
    }

    return [PSCustomObject]@{
        Process     = $proc
        Pid         = $pidVal
        CreateTicks = $createTicks
        Hwnd        = $hwnd
    }
}

function Close-TargetWindow {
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
        [NorelTools.ResizeBench.Win32]::ClearTopMost($hwnd)
        $exitSw = [System.Diagnostics.Stopwatch]::StartNew()
        [void][NorelTools.ResizeBench.Win32]::SendClose($hwnd)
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
        $snap = [NorelTools.ResizeBench.Win32]::SnapshotProcesses()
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

$expandedExes = @($ExePath | ForEach-Object { $_ -split '[,;]' } | ForEach-Object { $_.Trim() } | Where-Object { $_ -ne "" })
if ($expandedExes.Count -eq 0) {
    $targetDir = Get-CargoTargetDir -RootDir $RepoRoot
    $autoFound = New-Object System.Collections.Generic.List[string]
    foreach ($name in @("norel-studio-gpui-fast.exe", "norel-studio-gpui-pre.exe")) {
        $cand = Join-Path $targetDir "release\$name"
        if (Test-Path -LiteralPath $cand -PathType Leaf) { $autoFound.Add($cand) }
    }
    if ($autoFound.Count -eq 0) {
        foreach ($rel in @("release\norel-studio.exe", "debug\norel-studio.exe")) {
            $cand = Join-Path $targetDir $rel
            if (Test-Path -LiteralPath $cand -PathType Leaf) { $autoFound.Add($cand); break }
        }
    }
    if ($autoFound.Count -eq 0) {
        throw "No -ExePath provided and no built norel-studio binary found under '$targetDir'. Run 'cargo build --release -p norel-studio' first or pass -ExePath."
    }
    $expandedExes = $autoFound.ToArray()
}
$expandedPages = @($Pages | ForEach-Object { $_ -split '[,;]' } | ForEach-Object { $_.Trim() } | Where-Object { $_ -ne "" })
$resolvedExes = @($expandedExes | ForEach-Object { Resolve-ExecutablePath -PathOrName $_ })
$Pages = $expandedPages
$allRuns = New-Object System.Collections.Generic.List[object]
$totalOrphans = 0

Write-Host "=== Windows 11 Window Resize Benchmark (Test A: Modal+Paint | Test B: 120Hz SWP | Test C: Modal No-Redraw Cadence) ===" -ForegroundColor Yellow
Write-Host ("Config: Preset={0}, Theme={1}, Seed={2}, Inspector={3}, Pages=[{4}], DirectComp={5}, DragDelta={6}px, SWP={7}@{8}Hz, ModalC={9}@{10}Hz" -f `
    $Preset, $Theme, $Seed, $Inspector, ($Pages -join ","), $(if ($DisableDirectComposition) { "OFF (GPUI_DISABLE_DIRECT_COMPOSITION=1)" } else { "ON (default)" }), $DragDeltaPx, $SetWindowPosSteps, $TargetHz, $ModalSteps, $ModalTargetHz)

foreach ($exe in $resolvedExes) {
    $backend = Get-BackendLabel -ExeFullPath $exe
    foreach ($page in $Pages) {
        $cliArgs = @(
            "--page", $page,
            "--preset", $Preset,
            "--theme", $Theme,
            "--seed", $Seed,
            "--inspector", $Inspector
        )

        Write-Host ""
        Write-Host (">>> [{0} | --page {1}] Launching {2}" -f $backend, $page, [System.IO.Path]::GetFileName($exe)) -ForegroundColor Cyan

        $session = Start-TargetWindow -ResolvedExe $exe -CliArgs $cliArgs -TimeoutSec $StartupTimeoutSeconds -WarmupSec $WarmupSeconds -DisableDirectComp ([bool]$DisableDirectComposition)
        $dragObj = $null
        $swpObj = $null
        $modalCObj = $null
        $closeRes = $null

        try {
            if (-not $SkipMouseDrag) {
                Write-Host ("    [Test A] Modal drag-resize ({0}x2 steps, ~{1}ms/leg, {2}px sweep)..." -f $DragStepsPerLeg, $DragDurationPerLegMs, $DragDeltaPx)
                $d = [NorelTools.ResizeBench.Win32]::RunMouseBorderDragTest(
                    $session.Hwnd, $session.Pid, $DragStepsPerLeg, $DragDurationPerLegMs, $DragDeltaPx
                )
                $dragObj = [ordered]@{
                    engaged                   = $d.Engaged
                    mode                      = $d.Mode
                    sendinput_error           = $d.SendInputError
                    hit_name                  = $d.HitName
                    hit_code                  = $d.HitCode
                    start_size                = "$($d.StartWidth)x$($d.StartHeight)"
                    min_width_px              = $d.MinWidth
                    max_width_px              = $d.MaxWidth
                    end_width_px              = $d.EndWidth
                    width_range_px            = $d.WidthRangePx
                    requested_steps           = $d.RequestedSteps
                    observed_size_commits     = $d.ObservedSizeCommits
                    drag_elapsed_ms           = $d.DragElapsedMs
                    size_commit_hz            = $d.SizeCommitHz
                    avg_resize_ms             = $d.AvgResizeMs
                    avg_paint_ms              = $d.AvgPaintMs
                    avg_commit_gap_ms         = $d.AvgCommitGapMs
                    p50_commit_gap_ms         = $d.P50CommitGapMs
                    p95_commit_gap_ms         = $d.P95CommitGapMs
                    max_freeze_gap_ms         = $d.MaxFreezeGapMs
                    dwm_refresh_hz            = $d.DwmRefreshHz
                    dwm_frames_complete_delta = $d.DwmFramesCompleteDelta
                    dwm_frames_dropped_delta  = $d.DwmFramesDroppedDelta
                    cpu_pct_total             = $d.CpuPctTotalMachine
                    cpu_pct_1core             = $d.CpuPctSingleCore
                    cpu_ms                    = $d.CpuMs
                    pws_before_MiB            = $d.PrivateWsBeforeMiB
                    pws_peak_MiB              = $d.PrivateWsPeakMiB
                    pws_after_MiB             = $d.PrivateWsAfterMiB
                    notes                     = $d.Notes
                }
                Write-Host ("      mode={0}, engaged={1} (range={2}px), commits={3}/{4} ({5} Hz), resize/paint avg={6}/{7}ms, frame avg/p95/max={8}/{9}/{10} ms, elapsed={11} ms, CPU={12}% ({13}% 1c), PWS={14}/{15}/{16} MiB" -f `
                    $d.Mode, $d.Engaged, $d.WidthRangePx, $d.ObservedSizeCommits, $d.RequestedSteps, $d.SizeCommitHz, `
                    $d.AvgResizeMs, $d.AvgPaintMs, $d.AvgCommitGapMs, $d.P95CommitGapMs, $d.MaxFreezeGapMs, $d.DragElapsedMs, `
                    $d.CpuPctTotalMachine, $d.CpuPctSingleCore, $d.PrivateWsBeforeMiB, $d.PrivateWsPeakMiB, $d.PrivateWsAfterMiB) -ForegroundColor $(if ($d.Engaged) { "Green" } else { "Yellow" })
            }

            if (-not $SkipSetWindowPos) {
                [System.Threading.Thread]::Sleep(300)
                Write-Host ("    [Test B] Programmatic SetWindowPos sweep ({0} steps @ {1}Hz target, {2}px sweep)..." -f $SetWindowPosSteps, $TargetHz, $DragDeltaPx)
                $s = [NorelTools.ResizeBench.Win32]::RunSetWindowPosSweepTest(
                    $session.Hwnd, $session.Pid, $SetWindowPosSteps, $TargetHz, $DragDeltaPx
                )
                $swpObj = [ordered]@{
                    steps                     = $s.Steps
                    target_hz                 = $s.TargetHz
                    start_size                = "$($s.StartWidth)x$($s.StartHeight)"
                    min_width_px              = $s.MinWidth
                    max_width_px              = $s.MaxWidth
                    total_elapsed_ms          = $s.TotalElapsedMs
                    effective_hz              = $s.EffectiveHz
                    avg_call_ms               = $s.AvgCallMs
                    p50_call_ms               = $s.P50CallMs
                    p95_call_ms               = $s.P95CallMs
                    max_call_ms               = $s.MaxCallMs
                    dwm_frames_complete_delta = $s.DwmFramesCompleteDelta
                    dwm_frames_dropped_delta  = $s.DwmFramesDroppedDelta
                    cpu_pct_total             = $s.CpuPctTotalMachine
                    cpu_pct_1core             = $s.CpuPctSingleCore
                    cpu_ms                    = $s.CpuMs
                    pws_before_MiB            = $s.PrivateWsBeforeMiB
                    pws_peak_MiB              = $s.PrivateWsPeakMiB
                    pws_after_MiB             = $s.PrivateWsAfterMiB
                }
                Write-Host ("      call avg/p50/p95/max={0}/{1}/{2}/{3} ms, effective={4} Hz (elapsed={5} ms), CPU={6}% ({7}% 1c), PWS={8}/{9}/{10} MiB" -f `
                    $s.AvgCallMs, $s.P50CallMs, $s.P95CallMs, $s.MaxCallMs, $s.EffectiveHz, $s.TotalElapsedMs, `
                    $s.CpuPctTotalMachine, $s.CpuPctSingleCore, $s.PrivateWsBeforeMiB, $s.PrivateWsPeakMiB, $s.PrivateWsAfterMiB) -ForegroundColor Cyan
            }

            if (-not $SkipModalCadence) {
                [System.Threading.Thread]::Sleep(300)
                Write-Host ("    [Test C] Real modal drag cadence (WM_ENTERSIZEMOVE, NO RedrawWindow, {0} steps @ {1}Hz, {2}px sweep)..." -f $ModalSteps, $ModalTargetHz, $DragDeltaPx)
                $mc = [NorelTools.ResizeBench.Win32]::RunModalNoRedrawSweepTest(
                    $session.Hwnd, $session.Pid, $ModalSteps, $ModalTargetHz, $DragDeltaPx
                )
                $modalCObj = [ordered]@{
                    steps                     = $mc.Steps
                    target_hz                 = $mc.TargetHz
                    start_size                = "$($mc.StartWidth)x$($mc.StartHeight)"
                    min_width_px              = $mc.MinWidth
                    max_width_px              = $mc.MaxWidth
                    end_width_px              = $mc.EndWidth
                    total_elapsed_ms          = $mc.TotalElapsedMs
                    effective_hz              = $mc.EffectiveHz
                    avg_call_ms               = $mc.AvgCallMs
                    p50_call_ms               = $mc.P50CallMs
                    p95_call_ms               = $mc.P95CallMs
                    max_call_ms               = $mc.MaxCallMs
                    coalesced_lt05ms_calls    = $mc.CoalescedFastCalls
                    coalesced_pct             = $mc.CoalescedPct
                    medium_05_to_3ms_calls    = $mc.MediumResizeCalls
                    sync_paint_ge3ms_calls    = $mc.SyncPaintCalls
                    sync_paint_hz             = $mc.SyncPaintHz
                    dwm_refresh_hz            = $mc.DwmRefreshHz
                    dwm_frames_displayed_delta = $mc.DwmFramesDisplayedDelta
                    dwm_frames_available_delta = $mc.DwmFramesAvailableDelta
                    cpu_pct_total             = $mc.CpuPctTotalMachine
                    cpu_pct_1core             = $mc.CpuPctSingleCore
                    cpu_ms                    = $mc.CpuMs
                    post_exit_idle_cpu_1core  = $mc.PostExitIdleCpuPct1Core
                    pws_before_MiB            = $mc.PrivateWsBeforeMiB
                    pws_peak_MiB              = $mc.PrivateWsPeakMiB
                    pws_after_MiB             = $mc.PrivateWsAfterMiB
                }
                Write-Host ("      call avg/p50/p95/max={0}/{1}/{2}/{3} ms, eff={4} Hz, coalesced(<0.5ms)={5}/{6} ({7}%), syncPaint(>=3ms)={8} ({9} Hz), CPU={10}% 1c, postIdle={11}% 1c, PWS={12}/{13}/{14} MiB" -f `
                    $mc.AvgCallMs, $mc.P50CallMs, $mc.P95CallMs, $mc.MaxCallMs, $mc.EffectiveHz, `
                    $mc.CoalescedFastCalls, $mc.Steps, $mc.CoalescedPct, $mc.SyncPaintCalls, $mc.SyncPaintHz, `
                    $mc.CpuPctSingleCore, $mc.PostExitIdleCpuPct1Core, $mc.PrivateWsBeforeMiB, $mc.PrivateWsPeakMiB, $mc.PrivateWsAfterMiB) -ForegroundColor Green
            }

            $closeRes = Close-TargetWindow -Session $session
            $totalOrphans += $closeRes.OrphanCount
            Write-Host ("    [Close] CleanExit={0} ({1}ms, code={2}), orphan_count={3}" -f `
                $closeRes.CleanExit, $closeRes.ExitTimeMs, $closeRes.ExitCode, $closeRes.OrphanCount) -ForegroundColor $(if ($closeRes.OrphanCount -eq 0) { "Green" } else { "Red" })

            $allRuns.Add([ordered]@{
                backend      = $backend
                exe_path     = $exe
                page         = $page
                args         = @($cliArgs)
                testA_drag   = $dragObj
                testB_swp    = $swpObj
                testC_modal  = $modalCObj
                clean_exit   = $closeRes.CleanExit
                exit_time_ms = $closeRes.ExitTimeMs
                exit_code    = $closeRes.ExitCode
                orphan_count = $closeRes.OrphanCount
            })
        }
        catch {
            if ($null -eq $closeRes) {
                try { [void](Close-TargetWindow -Session $session) } catch { }
            }
            throw
        }
    }
}

$report = [ordered]@{
    timestamp_utc = [DateTime]::UtcNow.ToString("o")
    logical_cores = [System.Environment]::ProcessorCount
    config        = [ordered]@{
        preset                  = $Preset
        theme                   = $Theme
        seed                    = $Seed
        inspector               = $Inspector
        pages                   = @($Pages)
        drag_steps_per_leg      = $DragStepsPerLeg
        drag_duration_per_leg_ms = $DragDurationPerLegMs
        drag_delta_px           = $DragDeltaPx
        swp_steps               = $SetWindowPosSteps
        swp_target_hz           = $TargetHz
        modal_steps             = $ModalSteps
        modal_target_hz         = $ModalTargetHz
    }
    total_orphans = $totalOrphans
    runs          = $allRuns.ToArray()
}

if (-not [string]::IsNullOrWhiteSpace($OutJson)) {
    $outFull = [System.IO.Path]::GetFullPath($OutJson)
    $outDir = [System.IO.Path]::GetDirectoryName($outFull)
    if (-not [string]::IsNullOrWhiteSpace($outDir) -and -not (Test-Path -LiteralPath $outDir)) {
        New-Item -ItemType Directory -Path $outDir -Force | Out-Null
    }
    $report | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $outFull -Encoding utf8NoBOM
}

Write-Host ""
Write-Host "=== Test A Summary: Modal Drag-Resize (WM_ENTERSIZEMOVE) ===" -ForegroundColor Yellow
$dragTable = foreach ($r in $allRuns) {
    if ($null -ne $r.testA_drag) {
        $d = $r.testA_drag
        [PSCustomObject]@{
            Backend     = $r.backend
            Page        = $r.page
            RangePx     = $d.width_range_px
            CommitHz    = $d.size_commit_hz
            ResizeAvgMs = $d.avg_resize_ms
            PaintAvgMs  = $d.avg_paint_ms
            FrameAvgMs  = $d.avg_commit_gap_ms
            FrameP95Ms  = $d.p95_commit_gap_ms
            FrameMaxMs  = $d.max_freeze_gap_ms
            Cpu1Core    = "$($d.cpu_pct_1core)%"
            PWS_B_P_A   = "$($d.pws_before_MiB)/$($d.pws_peak_MiB)/$($d.pws_after_MiB)"
            Orphans     = $r.orphan_count
        }
    }
}
if ($null -ne $dragTable) {
    $dragTable | Format-Table -AutoSize | Out-String | Write-Host
}

Write-Host "=== Test B Summary: Synchronous SetWindowPos Sweep (${SetWindowPosSteps} steps @ ${TargetHz}Hz) ===" -ForegroundColor Yellow
$swpTable = foreach ($r in $allRuns) {
    if ($null -ne $r.testB_swp) {
        $s = $r.testB_swp
        [PSCustomObject]@{
            Backend   = $r.backend
            Page      = $r.page
            AvgCallMs = $s.avg_call_ms
            P50CallMs = $s.p50_call_ms
            P95CallMs = $s.p95_call_ms
            MaxCallMs = $s.max_call_ms
            EffHz     = $s.effective_hz
            ElapsedMs = $s.total_elapsed_ms
            Cpu1Core  = "$($s.cpu_pct_1core)%"
            PWS_B_P_A = "$($s.pws_before_MiB)/$($s.pws_peak_MiB)/$($s.pws_after_MiB)"
            Orphans   = $r.orphan_count
        }
    }
}
if ($null -ne $swpTable) {
    $swpTable | Format-Table -AutoSize | Out-String | Write-Host
}

Write-Host "=== Test C Summary: Real Modal Drag Cadence (WM_ENTERSIZEMOVE, NO RedrawWindow, ${ModalSteps} @ ${ModalTargetHz}Hz) ===" -ForegroundColor Yellow
$modalCTable = foreach ($r in $allRuns) {
    if ($null -ne $r.testC_modal) {
        $mc = $r.testC_modal
        [PSCustomObject]@{
            Backend      = $r.backend
            Page         = $r.page
            AvgMs        = $mc.avg_call_ms
            P50Ms        = $mc.p50_call_ms
            P95Ms        = $mc.p95_call_ms
            MaxMs        = $mc.max_call_ms
            EffHz        = $mc.effective_hz
            CoalescedPct = "$($mc.coalesced_pct)% ($($mc.coalesced_lt05ms_calls))"
            SyncPaintHz  = "$($mc.sync_paint_hz) ($($mc.sync_paint_ge3ms_calls))"
            Cpu1c        = "$($mc.cpu_pct_1core)%"
            PostIdle1c   = "$($mc.post_exit_idle_cpu_1core)%"
            PWS_B_P_A    = "$($mc.pws_before_MiB)/$($mc.pws_peak_MiB)/$($mc.pws_after_MiB)"
            Orphans      = $r.orphan_count
        }
    }
}
if ($null -ne $modalCTable) {
    $modalCTable | Format-Table -AutoSize | Out-String | Write-Host
}

if (-not [string]::IsNullOrWhiteSpace($OutJson)) {
    Write-Host "JSON written to: $([System.IO.Path]::GetFullPath($OutJson))" -ForegroundColor DarkGray
}

if ($totalOrphans -gt 0) {
    Write-Error "Zero-orphan check FAILED: total_orphans=$totalOrphans"
    exit 2
}

exit 0
