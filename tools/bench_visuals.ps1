#Requires -Version 7.0
<#
.SYNOPSIS
    Capture the eight default Studio appearances or the V0/V1/V2 matrix.
    -Baseline captures ordinary startup states on an older binary. These
    captures are for visual review only and never update acceptance status.
#>
[CmdletBinding(DefaultParameterSetName="Capture")]
param(
    [Parameter(Mandatory,ParameterSetName="Capture")][string]$ExePath,
    [Parameter(Mandatory,ParameterSetName="Capture")][string]$OutDir,
    [Parameter(Mandatory,ParameterSetName="List")][switch]$List,
    [ValidateSet("precision","tonal","paper","atmosphere","tactile","swiss","terminal","ceramic","all")]
    [string[]]$Preset = @("all"),
    [ValidateSet("fast", "pre")][string]$Backend = "fast",
    [ValidateSet("Defaults", "V0", "V1", "V2")][string]$Batch = "Defaults",
    [switch]$Baseline,
    [switch]$ScreenCaptureMica,
    [ValidateRange(1, 60)][int]$WaitSeconds = 3
)
Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"
. (Join-Path $PSScriptRoot "interaction_metrics.ps1")
if ($Baseline -and $Batch -ne "Defaults") { throw "Baseline is only for default startup shots." }
$matrix = Import-Csv (Join-Path $PSScriptRoot "../docs/modules/assets/slice8-matrix.csv")
$defaults = @{}
foreach ($row in $matrix) {
    if ($row.batch -eq "P") { $defaults[$row.preset] = $row.theme }
}
$cases = @($matrix | Where-Object {
    ($Preset -contains "all" -or $Preset -contains $_.preset) -and
    $_.backend -eq "backend-gpui-$Backend" -and ($_.batch -eq $Batch -or
    ($Batch -eq "Defaults" -and $_.batch -eq "V0" -and $_.theme -eq $defaults[$_.preset]))
} | Sort-Object preset, theme, scenario)
if (!$cases.Count) { throw "No visual cases for $Batch / $Backend." }
if ($List) { return $cases }
Add-Type -AssemblyName System.Drawing
$hostDisplay = Get-NorelHostDisplayInfo
if ($null -ne $hostDisplay.dpi_pct -and $hostDisplay.dpi_pct -ne 100) {
    Write-Warning "Host DPI is $($hostDisplay.dpi_pct)% (matrix expects 100%). Captures retain physical resolution."
}
$exe = (Resolve-Path -LiteralPath $ExePath).Path
$hash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
$root = (New-Item -ItemType Directory -Path $OutDir).FullName
$items = [Collections.Generic.List[object]]::new()
$report = [ordered]@{
    batch=$Batch; baseline=[bool]$Baseline; backendLabel=$Backend; exeSHA256=$hash
    captured=(Get-Date).ToString("o"); host_display=$hostDisplay; planned=$cases.Count; shots=$items
}
foreach ($row in $cases) {
    $id = if ($Baseline) { "startup-$($row.preset)-$($row.page)" } else { $row.case_id }
    $png = Join-Path $root "$id.png"
    $flags = @("--page", $row.page, "--preset", $row.preset, "--theme", $row.theme,
        "--seed", $row.seed, "--density", $row.density,
        "--width", $row.width_logical, "--height", $row.height_logical)
    if (!$Baseline) { $flags += @("--visual-state", $row.scenario) }
    $capArgs = @{
        ExePath = $exe
        Args = $flags
        OutPath = $png
        WaitSeconds = $WaitSeconds
    }
    if ($ScreenCaptureMica -and $row.preset -eq "atmosphere" -and $row.theme -ne "oled") {
        $capArgs.PreferScreenCapture = $true
    }
    & (Join-Path $PSScriptRoot "capture_window.ps1") @capArgs
    $bitmap = [System.Drawing.Image]::FromFile($png)
    try {
        $items.Add([ordered]@{
            preset=$row.preset; theme=$row.theme; density=$row.density; page=$row.page
            state=$(if ($Baseline) { "startup" } else { $row.scenario })
            pixels="$($bitmap.Width) × $($bitmap.Height)"; file="$id.png"
            sha256=(Get-FileHash -LiteralPath $png -Algorithm SHA256).Hash
        })
    } finally { $bitmap.Dispose() }
    # Keep original pixel dimensions, hashes and progress even if a later case fails.
    $report | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $root "manifest.json") -Encoding utf8
}
foreach ($item in $items) {
    $item.image = "data:image/png;base64," + [Convert]::ToBase64String([IO.File]::ReadAllBytes((Join-Path $root $item.file)))
}
$template = Get-Content -LiteralPath (Join-Path $PSScriptRoot "visual_review.html") -Raw
$template.Replace("/*__REPORT__*/null", ($report | ConvertTo-Json -Compress -Depth 4)) |
    Set-Content -LiteralPath (Join-Path $root "Norel-review.html") -Encoding utf8
Write-Output (Join-Path $root "Norel-review.html")
