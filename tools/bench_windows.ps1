<#
.SYNOPSIS
    Honest Windows real-machine benchmark and zero-orphan verification script.

.DESCRIPTION
    Launches a Windows GUI executable, measures real cold-start time to first
    visible window, samples Task Manager Private Working Set (MiB), Working Set
    (MiB), and Private Commit (MiB) over a steady window, records binary size,
    cleanly closes the window via WM_CLOSE, and verifies zero surviving target
    or child (orphan) processes.

.PARAMETER ExePath
    Path to the executable to benchmark (or command name on PATH). If omitted,
    auto-discovers <cargo target_directory>/release/norel-studio.exe.

.PARAMETER Label
    Human-readable label for this benchmark run (defaults to exe basename).

.PARAMETER Args
    Optional command-line arguments passed verbatim to the executable.

.PARAMETER WarmupSeconds
    Seconds to wait after first visible window before sampling memory (default: 3).

.PARAMETER SampleSeconds
    Duration in seconds to sample memory metrics (default: 5).

.PARAMETER OutJson
    Optional output path to write full structured JSON benchmark results.

.PARAMETER StartupTimeoutSeconds
    Maximum seconds to wait for the first visible window (default: 30).

.PARAMETER SampleIntervalMs
    Milliseconds between memory samples during SampleSeconds (default: 250).

.EXAMPLE
    pwsh -NoLogo -NoProfile -File tools/bench_windows.ps1 `
        -Label "norel-studio-precision" `
        -Args @("--preset", "precision", "--theme", "dark") `
        -WarmupSeconds 3 -SampleSeconds 5 `
        -OutJson "bench_studio_precision.json"

.EXAMPLE
    pwsh -NoLogo -NoProfile -File tools/bench_windows.ps1 `
        -ExePath "target\release\norel-studio.exe" `
        -Label "norel-studio-workbench" `
        -Args @("--page", "workbench", "--preset", "precision", "--theme", "dark")
#>

[CmdletBinding()]
param(
    [string]$ExePath = "",

    [string]$Label = "",

    [Alias("ArgumentList")]
    [string[]]$Args = @(),

    [ValidateRange(0, 300)]
    [int]$WarmupSeconds = 3,

    [ValidateRange(1, 300)]
    [int]$SampleSeconds = 5,

    [string]$OutJson = "",

    [ValidateRange(1, 120)]
    [int]$StartupTimeoutSeconds = 30,

    [ValidateRange(50, 5000)]
    [int]$SampleIntervalMs = 250
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

if (-not ("NorelTools.Bench.Win32" -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

namespace NorelTools.Bench
{
    public struct WindowInfo
    {
        public IntPtr Handle;
        public int Left;
        public int Top;
        public int Width;
        public int Height;
        public string Title;
    }

    public struct MemoryMetrics
    {
        public bool Ok;
        public bool UsedEx2;
        public ulong PrivateWorkingSetBytes;
        public ulong WorkingSetBytes;
        public ulong CommitBytes;
        public ulong PeakWorkingSetBytes;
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
        private const int DWMWA_CLOAKED = 14;
        private const uint TH32CS_SNAPPROCESS = 0x00000002;
        private const uint PROCESS_QUERY_INFORMATION = 0x0400;
        private const uint PROCESS_QUERY_LIMITED_INFORMATION = 0x1000;
        private const uint PROCESS_VM_READ = 0x0010;

        [StructLayout(LayoutKind.Sequential)]
        public struct RECT
        {
            public int Left;
            public int Top;
            public int Right;
            public int Bottom;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct FILETIME
        {
            public uint dwLowDateTime;
            public uint dwHighDateTime;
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
        private static extern bool EnumWindows(EnumWindowsProc lpEnumFunc, IntPtr lParam);

        [DllImport("user32.dll")]
        private static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        public static extern bool IsWindowVisible(IntPtr hWnd);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool IsIconic(IntPtr hWnd);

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
        private static extern int GetWindowTextW(IntPtr hWnd, StringBuilder lpString, int nMaxCount);

        [DllImport("user32.dll", CharSet = CharSet.Unicode)]
        private static extern int GetClassNameW(IntPtr hWnd, StringBuilder lpClassName, int nMaxCount);

        [DllImport("user32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool PostMessageW(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);

        [DllImport("dwmapi.dll")]
        private static extern int DwmGetWindowAttribute(IntPtr hwnd, int dwAttribute, out int pvAttribute, int cbAttribute);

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
            IntPtr hProcess,
            out PROCESS_MEMORY_COUNTERS_EX2 ppsmemCounters,
            uint cb);

        [DllImport("psapi.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetProcessMemoryInfo(
            IntPtr hProcess,
            out PROCESS_MEMORY_COUNTERS_EX ppsmemCounters,
            uint cb);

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
            if (IntPtr.Size == 8)
            {
                return GetWindowLongPtr64(hWnd, GWL_EXSTYLE).ToInt64();
            }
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
            return (r.Right - r.Left) >= minDim && (r.Bottom - r.Top) >= minDim;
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
                long area = (long)(r.Right - r.Left) * (long)(r.Bottom - r.Top);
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

        public static WindowInfo GetWindowInfo(IntPtr hWnd)
        {
            var info = new WindowInfo { Handle = hWnd, Title = "" };
            RECT r;
            if (GetWindowRect(hWnd, out r))
            {
                info.Left = r.Left;
                info.Top = r.Top;
                info.Width = r.Right - r.Left;
                info.Height = r.Bottom - r.Top;
            }
            int len = GetWindowTextLengthW(hWnd);
            if (len > 0)
            {
                var sb = new StringBuilder(len + 1);
                GetWindowTextW(hWnd, sb, sb.Capacity);
                info.Title = sb.ToString();
            }
            return info;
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
                if (!GetProcessTimes(h, out create, out exit, out kernel, out user))
                {
                    return 0;
                }
                return ((long)create.dwHighDateTime << 32) | create.dwLowDateTime;
            }
            finally
            {
                CloseHandle(h);
            }
        }

        public static MemoryMetrics ReadMemoryMetrics(int pid)
        {
            var result = new MemoryMetrics();
            IntPtr h = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid);
            if (h == IntPtr.Zero)
            {
                h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
            }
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
                    result.PeakWorkingSetBytes = ex2.PeakWorkingSetSize.ToUInt64();
                    return result;
                }

                var ex = new PROCESS_MEMORY_COUNTERS_EX();
                ex.cb = (uint)Marshal.SizeOf<PROCESS_MEMORY_COUNTERS_EX>();
                if (GetProcessMemoryInfo(h, out ex, ex.cb))
                {
                    result.Ok = true;
                    result.UsedEx2 = false;
                    result.PrivateWorkingSetBytes = 0;
                    result.WorkingSetBytes = ex.WorkingSetSize.ToUInt64();
                    result.CommitBytes = ex.PrivateUsage.ToUInt64();
                    result.PeakWorkingSetBytes = ex.PeakWorkingSetSize.ToUInt64();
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
            if (snap == IntPtr.Zero || snap == new IntPtr(-1))
            {
                return list;
            }
            try
            {
                var entry = new PROCESSENTRY32W();
                entry.dwSize = (uint)Marshal.SizeOf<PROCESSENTRY32W>();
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

[NorelTools.Bench.Win32]::EnablePerMonitorDpiV2()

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
        [System.Collections.Generic.List[NorelTools.Bench.ProcEntry]]$Snapshot
    )
    $byParent = @{}
    $byPid = @{}
    foreach ($p in $Snapshot) {
        $byPid[$p.Pid] = $p
        if (-not $byParent.ContainsKey($p.ParentPid)) {
            $byParent[$p.ParentPid] = New-Object System.Collections.Generic.List[NorelTools.Bench.ProcEntry]
        }
        $byParent[$p.ParentPid].Add($p)
    }

    $result = New-Object System.Collections.Generic.List[NorelTools.Bench.ProcEntry]
    $queue = New-Object System.Collections.Generic.Queue[int]
    $visited = New-Object System.Collections.Generic.HashSet[int]
    [void]$visited.Add($RootPid)
    $queue.Enqueue($RootPid)

    while ($queue.Count -gt 0) {
        $curr = $queue.Dequeue()
        if ($byParent.ContainsKey($curr)) {
            foreach ($child in $byParent[$curr]) {
                if ($visited.Add($child.Pid)) {
                    # Guard against PID reuse: a genuine descendant cannot predate root creation.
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

function Read-ProcessMemorySample {
    param([int]$TargetPid)
    $m = [NorelTools.Bench.Win32]::ReadMemoryMetrics($TargetPid)
    if (-not $m.Ok) {
        return $null
    }

    $privateWsBytes = [double]$m.PrivateWorkingSetBytes
    $wsBytes = [double]$m.WorkingSetBytes
    $commitBytes = [double]$m.CommitBytes
    $source = "Win32_PROCESS_MEMORY_COUNTERS_EX2"

    if (-not $m.UsedEx2) {
        $source = "Win32_EX+CIM_PerfProc"
        $cim = Get-CimInstance -ClassName Win32_PerfFormattedData_PerfProc_Process -Filter "IDProcess = $TargetPid" -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($null -ne $cim) {
            $privateWsBytes = [double]$cim.WorkingSetPrivate
        }
    }

    return [PSCustomObject]@{
        PrivateWS_MiB  = $privateWsBytes / 1MB
        WorkingSet_MiB = $wsBytes / 1MB
        Commit_MiB     = $commitBytes / 1MB
        Source         = $source
    }
}

$resolvedExe = Resolve-ExecutablePath -PathOrName $ExePath
if ([string]::IsNullOrWhiteSpace($Label)) {
    $Label = [System.IO.Path]::GetFileNameWithoutExtension($resolvedExe)
}

$fileInfo = Get-Item -LiteralPath $resolvedExe
$binarySizeBytes = [int64]$fileInfo.Length
$binarySizeMB = [math]::Round($binarySizeBytes / 1MB, 2)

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
$coldStartMs = -1.0
$windowInfo = $null
$memorySource = ""

$privateWsSamples = New-Object System.Collections.Generic.List[double]
$workingSetSamples = New-Object System.Collections.Generic.List[double]
$commitSamples = New-Object System.Collections.Generic.List[double]
$primaryPrivateWsSamples = New-Object System.Collections.Generic.List[double]
$maxChildCount = 0
$cleanExit = $false
$exitTimeMs = -1.0
$exitCode = $null
$orphanCount = 0
$orphans = New-Object System.Collections.Generic.List[object]
$forcedCleanup = $false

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
    $started = $proc.Start()
    if (-not $started) {
        throw "Failed to start process: $resolvedExe"
    }
    $targetPid = $proc.Id
    $targetCreateTime = [NorelTools.Bench.Win32]::GetProcessCreateTimeTicks($targetPid)

    # Poll at ~10ms cadence for first visible, uncloaked window with real geometry
    $timeoutMs = $StartupTimeoutSeconds * 1000
    $pollIter = 0
    while ($startupSw.ElapsedMilliseconds -lt $timeoutMs) {
        $pollIter++
        $proc.Refresh()
        $mainHint = if (-not $proc.HasExited) { $proc.MainWindowHandle } else { [IntPtr]::Zero }

        # Fast path: check target PID directly on every 10ms tick
        $found = [NorelTools.Bench.Win32]::FindVisibleMainWindowForPids([int[]]@($targetPid), $mainHint)

        # Every 5th tick (~50ms) or if launcher exited cleanly, also check live descendants (e.g. Windows 11 AppX stubs)
        if ($found -eq [IntPtr]::Zero -and (($pollIter % 5 -eq 0) -or $proc.HasExited)) {
            $snap = [NorelTools.Bench.Win32]::SnapshotProcesses()
            $desc = Get-DescendantEntries -RootPid $targetPid -RootCreateTime $targetCreateTime -Snapshot $snap
            foreach ($d in $desc) { $trackedChildren[$d.Pid] = $d }
            if ($desc.Count -gt 0) {
                $candidatePids = New-Object System.Collections.Generic.List[int]
                $candidatePids.Add($targetPid)
                foreach ($d in $desc) { $candidatePids.Add($d.Pid) }
                $found = [NorelTools.Bench.Win32]::FindVisibleMainWindowForPids($candidatePids.ToArray(), [IntPtr]::Zero)
            } elseif ($proc.HasExited) {
                throw "Process exited before creating a visible window (PID=$targetPid, ExitCode=$($proc.ExitCode))."
            }
        }

        if ($found -ne [IntPtr]::Zero) {
            $startupSw.Stop()
            $coldStartMs = [math]::Round($startupSw.Elapsed.TotalMilliseconds, 1)
            $hwnd = $found
            $windowOwnerPid = [NorelTools.Bench.Win32]::GetWindowPid($hwnd)
            if ($windowOwnerPid -le 0) { $windowOwnerPid = $targetPid }
            $windowOwnerCreateTime = [NorelTools.Bench.Win32]::GetProcessCreateTimeTicks($windowOwnerPid)
            $windowInfo = [NorelTools.Bench.Win32]::GetWindowInfo($hwnd)
            break
        }
        [System.Threading.Thread]::Sleep(10)
    }

    if ($hwnd -eq [IntPtr]::Zero) {
        throw "Timed out after ${StartupTimeoutSeconds}s waiting for a visible window from PID=$targetPid ($resolvedExe)."
    }

    # Helper to gather live PIDs in the target/window-owner process tree
    $collectLiveTree = {
        $snap = [NorelTools.Bench.Win32]::SnapshotProcesses()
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

    # Warmup period while monitoring process liveness and child tree
    if ($WarmupSeconds -gt 0) {
        $warmSw = [System.Diagnostics.Stopwatch]::StartNew()
        $warmMs = $WarmupSeconds * 1000
        while ($warmSw.ElapsedMilliseconds -lt $warmMs) {
            $tree = & $collectLiveTree
            if (-not $tree.OwnerOk) {
                throw "Target GUI process exited unexpectedly during warmup (WindowOwnerPID=$windowOwnerPid)."
            }
            $childCount = [math]::Max(0, $tree.LivePids.Count - 1)
            if ($childCount -gt $maxChildCount) { $maxChildCount = $childCount }
            $rem = $warmMs - $warmSw.ElapsedMilliseconds
            if ($rem -gt 0) {
                [System.Threading.Thread]::Sleep([math]::Min(200, [int]$rem))
            }
        }
    }

    # Memory sampling over SampleSeconds (measures full live tree + primary window owner)
    $sampleSw = [System.Diagnostics.Stopwatch]::StartNew()
    $sampleMs = $SampleSeconds * 1000
    do {
        $tree = & $collectLiveTree
        if (-not $tree.OwnerOk) {
            throw "Target GUI process exited unexpectedly during memory sampling (WindowOwnerPID=$windowOwnerPid)."
        }

        $childCount = [math]::Max(0, $tree.LivePids.Count - 1)
        if ($childCount -gt $maxChildCount) { $maxChildCount = $childCount }

        $sumPws = 0.0
        $sumWs = 0.0
        $sumCommit = 0.0
        $ownerPws = 0.0
        $gotAny = $false

        foreach ($lpid in $tree.LivePids) {
            $s = Read-ProcessMemorySample -TargetPid $lpid
            if ($null -ne $s) {
                $sumPws += $s.PrivateWS_MiB
                $sumWs += $s.WorkingSet_MiB
                $sumCommit += $s.Commit_MiB
                if ($lpid -eq $windowOwnerPid) { $ownerPws = $s.PrivateWS_MiB }
                if ([string]::IsNullOrEmpty($memorySource)) { $memorySource = $s.Source }
                $gotAny = $true
            }
        }

        if ($gotAny) {
            $privateWsSamples.Add($sumPws)
            $workingSetSamples.Add($sumWs)
            $commitSamples.Add($sumCommit)
            $primaryPrivateWsSamples.Add($ownerPws)
        }

        $rem = $sampleMs - $sampleSw.ElapsedMilliseconds
        if ($rem -gt 0) {
            [System.Threading.Thread]::Sleep([math]::Min($SampleIntervalMs, [int]$rem))
        }
    } while ($sampleSw.ElapsedMilliseconds -lt $sampleMs)

    if ($privateWsSamples.Count -eq 0) {
        throw "Failed to collect any memory samples for PID=$windowOwnerPid."
    }

    # Final pre-close tree snapshot
    $preTree = & $collectLiveTree

    # Refresh handle and send WM_CLOSE cleanly
    $closeHwnd = [NorelTools.Bench.Win32]::FindVisibleMainWindowForPids($preTree.LivePids.ToArray(), [IntPtr]::Zero)
    if ($closeHwnd -eq [IntPtr]::Zero) { $closeHwnd = $hwnd }

    $exitSw = [System.Diagnostics.Stopwatch]::StartNew()
    $sentClose = $false
    if ($closeHwnd -ne [IntPtr]::Zero) {
        $sentClose = [NorelTools.Bench.Win32]::SendClose($closeHwnd)
    }
    if (-not $sentClose -and -not $proc.HasExited) {
        [void]$proc.CloseMainWindow()
    }

    $closeTimeoutMs = 5000
    while ($exitSw.ElapsedMilliseconds -lt $closeTimeoutMs) {
        $snapCheck = [NorelTools.Bench.Win32]::SnapshotProcesses()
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

    # Brief grace window for any child processes to finish tearing down cleanly
    $graceMs = [math]::Max(200, [math]::Min(1000, $closeTimeoutMs - [int]$exitSw.ElapsedMilliseconds))
    $graceSw = [System.Diagnostics.Stopwatch]::StartNew()
    while ($graceSw.ElapsedMilliseconds -lt $graceMs) {
        $postCheck = & $collectLiveTree
        if ($postCheck.LivePids.Count -eq 0) { break }
        [System.Threading.Thread]::Sleep(50)
    }

    # Final authoritative orphan audit
    $finalTree = & $collectLiveTree
    foreach ($opid in $finalTree.LivePids) {
        $entry = $finalTree.Map[$opid]
        $role = if ($opid -eq $targetPid) { "target" } elseif ($opid -eq $windowOwnerPid) { "window_owner" } else { "child" }
        $orphans.Add([PSCustomObject]@{ Pid = $entry.Pid; Name = $entry.Name; Role = $role })
    }
    $orphanCount = $orphans.Count

    # Honest hygiene: clean up any leaked processes AFTER recording real orphan_count
    if ($orphanCount -gt 0) {
        $cleanExit = $false
        $forcedCleanup = $true
        foreach ($o in $orphans) {
            try {
                Stop-Process -Id $o.Pid -Force -ErrorAction SilentlyContinue
            } catch { }
        }
    }
}
catch {
    # Ensure we never leak spawned processes on benchmark error
    if ($hwnd -ne [IntPtr]::Zero) {
        try { [void][NorelTools.Bench.Win32]::SendClose($hwnd) } catch { }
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

function Measure-Stats {
    param([System.Collections.Generic.List[double]]$Values)
    $sum = 0.0
    $min = [double]::PositiveInfinity
    $max = [double]::NegativeInfinity
    foreach ($v in $Values) {
        $sum += $v
        if ($v -lt $min) { $min = $v }
        if ($v -gt $max) { $max = $v }
    }
    return [PSCustomObject]@{
        Avg = [math]::Round($sum / $Values.Count, 2)
        Peak = [math]::Round($max, 2)
        Min = [math]::Round($min, 2)
    }
}

$pwsStats = Measure-Stats -Values $privateWsSamples
$wsStats = Measure-Stats -Values $workingSetSamples
$commitStats = Measure-Stats -Values $commitSamples
$primaryPwsStats = Measure-Stats -Values $primaryPrivateWsSamples

$result = [ordered]@{
    label                  = $Label
    timestamp_utc          = [DateTime]::UtcNow.ToString("o")
    exe_path               = $resolvedExe
    args                   = @($Args)
    pid                    = $targetPid
    window_owner_pid       = $windowOwnerPid
    window_title           = if ($null -ne $windowInfo) { $windowInfo.Title } else { "" }
    window_size            = if ($null -ne $windowInfo) { "$($windowInfo.Width)x$($windowInfo.Height)" } else { "" }
    binary_size_bytes      = $binarySizeBytes
    binary_size_mb         = $binarySizeMB
    cold_start_ms          = $coldStartMs
    warmup_seconds         = $WarmupSeconds
    sample_seconds         = $SampleSeconds
    sample_count           = $privateWsSamples.Count
    memory_source          = $memorySource
    PrivateWS_MiB          = $pwsStats.Avg
    PrivateWS_Peak_MiB     = $pwsStats.Peak
    PrivateWS_Min_MiB      = $pwsStats.Min
    Primary_PrivateWS_MiB  = $primaryPwsStats.Avg
    WorkingSet_MiB         = $wsStats.Avg
    WorkingSet_Peak_MiB    = $wsStats.Peak
    Commit_MiB             = $commitStats.Avg
    Commit_Peak_MiB        = $commitStats.Peak
    max_child_processes    = $maxChildCount
    clean_exit             = $cleanExit
    exit_time_ms           = $exitTimeMs
    exit_code              = $exitCode
    orphan_count           = $orphanCount
    orphans                = $orphans.ToArray()
    forced_cleanup         = $forcedCleanup
}

if (-not [string]::IsNullOrWhiteSpace($OutJson)) {
    $outFull = [System.IO.Path]::GetFullPath($OutJson)
    $outDir = [System.IO.Path]::GetDirectoryName($outFull)
    if (-not [string]::IsNullOrWhiteSpace($outDir) -and -not (Test-Path -LiteralPath $outDir)) {
        New-Item -ItemType Directory -Path $outDir -Force | Out-Null
    }
    $result | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $outFull -Encoding utf8NoBOM
}

$rows = @(
    [PSCustomObject]@{ Metric = "Label"; Value = $result.label }
    [PSCustomObject]@{ Metric = "Executable"; Value = $result.exe_path }
    [PSCustomObject]@{ Metric = "Args"; Value = if ($Args.Count -gt 0) { $Args -join " " } else { "(none)" } }
    [PSCustomObject]@{ Metric = "Window"; Value = "$($result.window_size) [$($result.window_title)]" }
    [PSCustomObject]@{ Metric = "Binary Size (MB)"; Value = "$($result.binary_size_mb) MB ($($result.binary_size_bytes) bytes)" }
    [PSCustomObject]@{ Metric = "Cold Start (ms)"; Value = "$($result.cold_start_ms) ms" }
    [PSCustomObject]@{ Metric = "PrivateWS_MiB (Avg / Peak)"; Value = "$($result.PrivateWS_MiB) MiB / $($result.PrivateWS_Peak_MiB) MiB (min $($result.PrivateWS_Min_MiB) MiB)" }
    [PSCustomObject]@{ Metric = "WorkingSet_MiB (Avg / Peak)"; Value = "$($result.WorkingSet_MiB) MiB / $($result.WorkingSet_Peak_MiB) MiB" }
    [PSCustomObject]@{ Metric = "Commit_MiB (Avg / Peak)"; Value = "$($result.Commit_MiB) MiB / $($result.Commit_Peak_MiB) MiB" }
    [PSCustomObject]@{ Metric = "Memory Samples"; Value = "$($result.sample_count) over ${SampleSeconds}s (warmup ${WarmupSeconds}s, $($result.memory_source))" }
    [PSCustomObject]@{ Metric = "Clean Exit"; Value = "$($result.clean_exit) (exit_time=$($result.exit_time_ms) ms, code=$($result.exit_code))" }
    [PSCustomObject]@{ Metric = "orphan_count"; Value = "$($result.orphan_count) (max_children=$($result.max_child_processes))" }
)

Write-Host ""
Write-Host "=== Windows Benchmark Summary: $Label ===" -ForegroundColor Cyan
$rows | Format-Table -AutoSize | Out-String | Write-Host
if (-not [string]::IsNullOrWhiteSpace($OutJson)) {
    Write-Host "JSON written to: $([System.IO.Path]::GetFullPath($OutJson))" -ForegroundColor DarkGray
}

if ($orphanCount -gt 0) {
    Write-Error "Zero-orphan verification FAILED: orphan_count=$orphanCount (cleaned up after recording)."
    exit 2
}

exit 0
