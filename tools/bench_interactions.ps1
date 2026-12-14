#Requires -Version 7.0
<#
.SYNOPSIS
    Run the matrix against an explicitly supplied Studio binary, or analyze
    an existing CSV. Hz selects a workload label and a diagnostic threshold.
    The script does not change or measure the display refresh rate.
#>
[CmdletBinding(DefaultParameterSetName="Run")]
param(
    [Parameter(Mandatory,ParameterSetName="Run")][string]$ExePath,
    [Parameter(Mandatory,ParameterSetName="Run")][string]$OutDir,
    [Parameter(Mandatory,ParameterSetName="Analyze")][string]$Trace,
    [Parameter(Mandatory,ParameterSetName="List")][switch]$List,
    [ValidateSet("fast", "pre")][string]$Backend = "fast",
    [ValidateSet(60,120)][int]$Hz = 120,
    [ValidateSet("precision","tonal","paper","atmosphere","tactile","swiss","terminal","ceramic","all")]
    [string[]]$Preset = @("precision","ceramic"),
    [ValidateSet("S1","C1","G1","S4","G4","G4Fit")][string[]]$Scenario = @("S1","C1","G1"),
    [switch]$Lite,
    [switch]$Quick
)
Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"
. (Join-Path $PSScriptRoot "interaction_metrics.ps1")
if ($Trace) {
    Measure-NorelReplay -Rows @(Import-Csv -LiteralPath $Trace) -Hz $Hz | ConvertTo-Json -Depth 6
    return
}
$matrix = Import-Csv (Join-Path $PSScriptRoot "../docs/modules/assets/slice8-matrix.csv")
$cases = @($matrix | Where-Object {
    $_.batch -eq "P" -and $_.backend -eq "backend-gpui-$Backend" -and [int]$_.refresh_hz -eq $Hz -and
    ($Preset -contains "all" -or $Preset -contains $_.preset) -and $Scenario -contains $_.scenario
})
if (!$cases.Count) { throw "Selection did not match any performance cases." }
if ($List) { return $cases }
$exe = (Resolve-Path -LiteralPath $ExePath).Path
$root = (New-Item -ItemType Directory -Path $OutDir).FullName
$hash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
$hostDisplay = Get-NorelHostDisplayInfo
if ($null -ne $hostDisplay.dpi_pct -and $hostDisplay.dpi_pct -ne 100) {
    Write-Warning "Host DPI is $($hostDisplay.dpi_pct)% (matrix expects 100%). Results are recorded with actual scale."
}
if ($hostDisplay.displays.Count -gt 0 -and -not ($hostDisplay.displays.refresh_hz -contains $Hz)) {
    $actualHz = ($hostDisplay.displays | ForEach-Object { "$($_.name)@$($_.refresh_hz)Hz" }) -join ", "
    Write-Warning "Requested label is ${Hz}Hz, active host display(s): $actualHz."
}
$metadata = [ordered]@{
    detailed=(!$Lite); binary_sha256=$hash; backend_label=$Backend; quick=[bool]$Quick
    started=(Get-Date).ToString("o"); os=[Environment]::OSVersion.VersionString
    refresh_label_hz=$Hz; host_display=$hostDisplay; present_source="NOT_MEASURED"
}
$metadata | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $root "run.json")
$invalid = 0
foreach ($row in $cases) {
    $reports = [Collections.Generic.List[object]]::new()
    $rounds = if ($Quick) { 1 } else { [int]$row.rounds }
    foreach ($round in 1..$rounds) {
        $id = "$($row.case_id)-$round"
        $file = Join-Path $root "$id.csv"
        $info = [Diagnostics.ProcessStartInfo]::new($exe)
        $info.UseShellExecute = $false
        $info.RedirectStandardError = $true
        # The window being tested must receive focus. No shell interpolates paths.
        foreach ($arg in @("--bench-interaction",$row.scenario,"--bench-out",$file,
            "--preset",$row.preset,"--theme",$row.theme,"--seed",$row.seed,"--density",$row.density,
            "--width",$row.width_logical,"--height",$row.height_logical)) {
            $info.ArgumentList.Add($arg)
        }
        if ($Quick) { $info.ArgumentList.Add("--bench-quick") }
        if ($Lite) { $info.ArgumentList.Add("--bench-lite") }
        $process = [Diagnostics.Process]::Start($info)
        $stderrTask = $process.StandardError.ReadToEndAsync()
        Grant-NorelForeground $process
        try {
            if (!$process.WaitForExit(60000)) {
                $process.Kill($true)
                $process.WaitForExit()
                throw "Replay timed out"
            }
            $stderr = $stderrTask.GetAwaiter().GetResult().Trim()
            $rows = @(if (Test-Path -LiteralPath $file) { Import-Csv -LiteralPath $file })
            if ($rows.Count -eq 0) {
                $detail = if ($stderr) { "empty-trace: $stderr" } else { "empty-trace (exit=$($process.ExitCode))" }
                throw $detail
            }
            $report = Measure-NorelReplay -Rows $rows -Hz $Hz
            if ($process.ExitCode -ne 0 -or $report.scenario -ne $row.scenario -or
                $report.seconds -ne $(if ($Quick) { 3 } else { [int]$row.seconds_per_round })) {
                $report.status = "INVALID"
                $msg = if ($stderr) { "wrong-workload-or-failed-process: $stderr" } else { "wrong-workload-or-failed-process (exit=$($process.ExitCode))" }
                $report.issues = @($report.issues) + $msg
            }
        } catch {
            $report = [pscustomobject]@{ status="INVALID"; issues=@($_.Exception.Message) }
        } finally { $process.Dispose() }
        $reports.Add($report)
        $report | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $root "$id.json")
        if ($report.status -eq "INVALID") { $invalid++ }
        Write-Output "$id $($report.status)"
    }
    Measure-NorelRounds $row.case_id $reports.ToArray() $rounds |
        Export-Csv -LiteralPath (Join-Path $root "summary.csv") -Append
}
if ($invalid) { throw "$invalid invalid rounds. Raw traces and diagnostics retained." }
