#Requires -Version 7.0
# Analyze application paints only. No inference about compositor presents.
function Get-NorelHostDisplayInfo {
    $dpiPct = $null
    $adapters = @()
    if ($IsWindows) {
        if (-not ("NorelHostWin32" -as [type])) {
            Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class NorelHostWin32 {
    [DllImport("user32.dll")]
    public static extern bool SetProcessDpiAwarenessContext(IntPtr dpiContext);
    [DllImport("user32.dll")]
    public static extern uint GetDpiForSystem();
    [DllImport("user32.dll")]
    public static extern bool AllowSetForegroundWindow(int dwProcessId);
    [DllImport("user32.dll")]
    public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")]
    public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
}
"@
        }
        try {
            [void][NorelHostWin32]::SetProcessDpiAwarenessContext([IntPtr](-4))
            $dpiPct = [int][math]::Round([NorelHostWin32]::GetDpiForSystem() * 100.0 / 96.0)
        } catch {}
        try {
            $adapters = @(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue |
                Where-Object { $null -ne $_.CurrentHorizontalResolution } |
                ForEach-Object {
                    [ordered]@{
                        name = $_.Name
                        width_px = [int]$_.CurrentHorizontalResolution
                        height_px = [int]$_.CurrentVerticalResolution
                        refresh_hz = [int]$_.CurrentRefreshRate
                    }
                })
        } catch {}
    }
    return [ordered]@{
        dpi_pct = $dpiPct
        displays = $adapters
    }
}

function Grant-NorelForeground([Diagnostics.Process]$Process) {
    if (-not $IsWindows) { return }
    if (-not ("NorelHostWin32" -as [type])) {
        [void](Get-NorelHostDisplayInfo)
    }
    try {
        [void][NorelHostWin32]::AllowSetForegroundWindow($Process.Id)
        $deadline = [DateTime]::UtcNow.AddSeconds(2)
        while (-not $Process.HasExited -and [DateTime]::UtcNow -lt $deadline) {
            $Process.Refresh()
            if ($Process.MainWindowHandle -ne [IntPtr]::Zero) {
                [void][NorelHostWin32]::ShowWindow($Process.MainWindowHandle, 9)
                [void][NorelHostWin32]::SetForegroundWindow($Process.MainWindowHandle)
                break
            }
            Start-Sleep -Milliseconds 30
        }
    } catch {}
}

function Get-NorelPercentile([double[]]$Values, [double]$Fraction) {
    if ($null -eq $Values -or $Values.Count -eq 0) { return $null }
    $sorted = $Values.Clone()
    [Array]::Sort($sorted)
    return $sorted[[int][Math]::Ceiling($sorted.Count * $Fraction) - 1]
}

function Measure-NorelReplay {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory)][object[]]$Rows,
        [Parameter(Mandatory)][ValidateSet(60, 120)][int]$Hz
    )
    $case = $Rows[0].scenario
    $detailed = [bool]::Parse($Rows[0].detailed)
    $seconds = [int]$Rows[0].seconds
    if ($case -notin "S1", "C1", "G1", "S4", "G4", "G4Fit" -or $seconds -notin 3, 15) { throw "Unknown trace format." }
    $isGraph = $case -in "G1", "G4", "G4Fit"
    $isScroll = $case -in "S1", "S4"
    $expected = if ($isScroll) {
        20 * $seconds
    } elseif ($case -eq "C1") {
        [int][Math]::Ceiling($seconds / 0.9) + 40 * $seconds / 3
    } else {
        240 * $seconds
    }
    $gaps = [Collections.Generic.List[object]]::new()
    $late = [Collections.Generic.List[double]]::new()
    $issues = [Collections.Generic.HashSet[string]]::new()
    $errors = @{ accent_error_px=$null; wire_error_px=$null; node_error_px=$null }
    $last = -1L
    $firstPaint = $null
    $lastPaint = -1L
    $seq = $skipped = $coalesced = $paints = $accentSamples = $changes = $merged = $pending = 0
    $lastPos = $null
    $scale = $null
    $end = 1000000L * $seconds
    $settleEnd = $end + 500000L
    foreach ($r in $Rows) {
        if ($r.scenario -ne $case -or [int]$r.seconds -ne $seconds -or $r.valid -ne "true" -or [bool]::Parse($r.detailed) -ne $detailed) {
            [void]$issues.Add("invalid-or-mixed-run")
        }
        $us = [long]$r.us
        if ($us -lt $last -or $us -lt 0 -or [string]$r.us -eq "") { throw "Invalid monotonic timestamp." }
        $last = $us
        if ($r.kind -eq "input") {
            $n = [int]$r.seq
            if ($n -le $seq -or $n -gt $expected -or [string]$r.due_us -eq "") { throw "Invalid input sequence." }
            $gap = $n - $seq - 1
            if ($isGraph) {
                # 240 Hz pointer moves supersede earlier positions when frame/timer interval > 4.167 ms.
                $coalesced += $gap
            } else {
                $skipped += $gap
            }
            $seq = $n
            $pending++
            $dueUs = [long]$r.due_us
            $delay = ($us - $dueUs) / 1000.0
            $late.Add($delay)
            if ($dueUs -ge $end -or $us -ge $settleEnd -or $delay -lt -0.1) {
                [void]$issues.Add("outside-input-window")
            }
            continue
        }
        if ($r.kind -ne "paint" -or [int]$r.seq -ne $seq) { throw "Unpaired paint sequence." }
        if ($null -eq $scale) { $scale = [double]$r.scale }
        if ($scale -le 0 -or [double]$r.scale -ne $scale) { [void]$issues.Add("scale-changed") }
        if ($pending -gt 1) { $merged += $pending - 1 }
        $pending = 0
        foreach ($key in @("accent_error_px","node_error_px","wire_error_px")) {
            if ($r.$key -ne "") {
                $value = [double]$r.$key
                if (![double]::IsFinite($value) -or $value -lt 0) { throw "Invalid $key." }
                if ($null -eq $errors[$key] -or $value -gt $errors[$key]) { $errors[$key] = $value }
                if ($key -eq "accent_error_px") { $accentSamples++ }
            }
        }
        if ($us -gt $end) { continue } # 500 ms settle tail
        $pos = if ($isScroll) {
            $r.scroll_y
        } elseif ($case -eq "C1") {
            $r.cursor_byte
        } else {
            "$($r.x_px),$($r.y_px)"
        }
        if ($pos -in "",",") { [void]$issues.Add("missing-position") }
        if ($null -ne $lastPos -and $pos -ne $lastPos) { $changes++ }
        $lastPos = $pos
        # C1 contains intentional pauses. Do not score it as continuous motion.
        if ($case -ne "C1" -and $lastPaint -ge 0) {
            $gaps.Add([pscustomobject]@{ ms=($us - $lastPaint)/1000.0; at_us=$us; seq=$seq })
        }
        if ($null -eq $firstPaint) { $firstPaint = $us }
        $lastPaint = $us
        $paints++
    }
    $skipped += $expected - $seq
    $effectiveInputHz = [math]::Round($late.Count / $seconds, 2)
    if ($skipped -gt 0 -or ($isGraph -and $effectiveInputHz -lt 30)) {
        [void]$issues.Add("missed-input-deadlines")
    }
    if ($paints -lt 2 -or $changes -eq 0) { [void]$issues.Add("no-motion") }
    if ($detailed -and $isGraph -and ($null -eq $errors.node_error_px -or $null -eq $errors.wire_error_px)) {
        [void]$issues.Add("missing-geometry")
    }
    $misaligned = @($errors.Keys | Where-Object { $null -ne $errors[$_] -and $errors[$_] -gt 1 })
    $times = @($gaps | ForEach-Object { $_.ms })
    $slow = @($times | Where-Object { $_ -gt 1500.0 / $Hz })
    $worst = @($gaps | Sort-Object ms -Descending | Select-Object -First 5)
    [pscustomobject]@{
        scenario=$case; seconds=$seconds; detailed=$detailed; requested_hz=$Hz; scale=$scale
        status=$(if ($issues.Count) {"INVALID"} else {"DIAGNOSTIC"})
        issues=@($issues | Sort-Object); scheduled=$expected; dispatched=$late.Count
        missed=$skipped; coalesced=$coalesced; effective_input_hz=$effectiveInputHz
        inputs_sharing_paint=$merged; paint_count=$paints; position_changes=$changes
        dispatch_late_p95_ms=Get-NorelPercentile $late.ToArray() 0.95
        app_paint_p95_ms=Get-NorelPercentile $times 0.95
        app_paint_p99_ms=Get-NorelPercentile $times 0.99
        app_slow_percent=$(if ($times.Count) {100 * $slow.Count / $times.Count})
        app_stalls=@($gaps | Where-Object { $_.ms -gt 50 }); worst_app_intervals=$worst
        app_first_paint_us=$firstPaint
        app_tail_gap_ms=$(if ($paints) { ($end - $lastPaint) / 1000.0 })
        accent_samples=$accentSamples; max_error_px=$errors; over_one_pixel=$misaligned
        display_present_p95_ms=$null; input_to_display_p95_ms=$null
    }
}

# Never silently average a dropped round into a valid group.
function Measure-NorelRounds([string]$CaseId, [object[]]$Reports, [int]$ExpectedRounds) {
    $complete = $Reports.Count -eq $ExpectedRounds -and
        @($Reports | Where-Object { $_.status -ne "DIAGNOSTIC" }).Count -eq 0
    $result = [ordered]@{
        case_id=$CaseId; rounds=$Reports.Count
        status=$(if ($complete) { "DIAGNOSTIC" } else { "INVALID" })
    }
    foreach ($metric in "app_paint_p95_ms","app_paint_p99_ms","app_slow_percent","dispatch_late_p95_ms") {
        $median = $worst = $null
        if ($complete) {
            $samples = @($Reports | ForEach-Object { if ($null -ne $_.$metric) { $_.$metric } })
            if ($samples.Count -eq $ExpectedRounds) {
                $median = Get-NorelPercentile $samples 0.5
                $worst = Get-NorelPercentile $samples 1
            }
        }
        $result["median_$metric"] = $median
        $result["worst_$metric"] = $worst
    }
    [pscustomobject]$result
}
