#Requires -Version 7.0
# Offline regression tests. All timestamps here are synthetic, never real measurements.
Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"
. (Join-Path $PSScriptRoot "interaction_metrics.ps1")
function Assert-ReplayResult([bool]$Condition,[string]$Message) {
    if (!$Condition) { throw $Message }
}

function New-TestTrace([string]$Case, [int]$Skip=0) {
    $count = @{S1=60; C1=44; G1=720}[$Case]
    $n = 0
    $seq = 0
    for ($t=0; $t -le 3000000; $t+=5000) {
        while ($n -lt $count) {
            $due = switch ($Case) {
                S1 { $n * 50000 }
                G1 { [math]::Floor($n * 1000000 / 240) }
                C1 { if ($n -lt 4) { $n * 300000 } else { 1000000 + ($n-4)*50000 } }
            }
            if ($due -gt $t) { break }
            $n++
            if ($n -eq $Skip) { continue }
            $seq = $n
            [pscustomobject]@{ scenario=$Case; seconds=3; valid="true"; detailed="true"; kind="input";
                us=$due; seq=$seq; due_us=$due }
        }
        if ($t -gt 1000000 -and $t -lt 1075000) { continue }
        [pscustomobject]@{ scenario=$Case; seconds=3; valid="true"; detailed="true"; kind="paint";
            us=$t; seq=$seq; scale="1.25"; cursor_byte=($n % 2).ToString(); scroll_y="-$t"
            x_px="$t"; y_px="40"; accent_error_px=$(if ($Case -eq "C1") {"0.3"} else {""})
            node_error_px=$(if ($Case -eq "G1") {"0.25"} else {""})
            wire_error_px=$(if ($Case -eq "G1") {"0.5"} else {""}) }
    }
}

$rows = @(New-TestTrace "S1")
$scroll = Measure-NorelReplay -Rows $rows -Hz 120
Assert-ReplayResult ($scroll.status -eq "DIAGNOSTIC" -and $scroll.app_paint_p95_ms -eq 5) "Unexpected S1 percentile"
Assert-ReplayResult ($scroll.app_stalls.Count -eq 1 -and $scroll.app_stalls[0].ms -eq 75) "Missed injected 75ms stall"
Assert-ReplayResult ($null -eq $scroll.display_present_p95_ms -and $null -eq $scroll.input_to_display_p95_ms) "Fabricated display metric"
$samples = @($scroll, $scroll.PSObject.Copy(), $scroll.PSObject.Copy())
$samples[1].app_paint_p95_ms = 15
$samples[2].app_paint_p95_ms = 7
$summary = Measure-NorelRounds "test" $samples 3
Assert-ReplayResult ($summary.median_app_paint_p95_ms -eq 7 -and $summary.worst_app_paint_p95_ms -eq 15) "Wrong cross-round statistics"
$samples[1].status = "INVALID"
$summary = Measure-NorelRounds "test" $samples 3
Assert-ReplayResult ($summary.status -eq "INVALID" -and $null -eq $summary.worst_app_paint_p95_ms) "Averaged an invalid round"
$rows[5].valid = "false"
Assert-ReplayResult ((Measure-NorelReplay -Rows $rows -Hz 60).status -eq "INVALID") "Ignored invalid flag"
$caret = Measure-NorelReplay -Rows @(New-TestTrace "C1") -Hz 60
Assert-ReplayResult ($caret.status -eq "DIAGNOSTIC" -and $null -eq $caret.app_paint_p95_ms -and $caret.accent_samples -gt 0) "C1 should exclude intentional pauses"
$missedWheel = Measure-NorelReplay -Rows @(New-TestTrace "S1" 10) -Hz 120
Assert-ReplayResult ($missedWheel.missed -eq 1 -and $missedWheel.status -eq "INVALID") "Lost discrete wheel sample was not detected"
$missedKey = Measure-NorelReplay -Rows @(New-TestTrace "C1" 5) -Hz 60
Assert-ReplayResult ($missedKey.missed -eq 1 -and $missedKey.status -eq "INVALID") "Lost discrete keystroke was not detected"
$dragCoalesced = Measure-NorelReplay -Rows @(New-TestTrace "G1" 18) -Hz 120
Assert-ReplayResult ($dragCoalesced.coalesced -eq 1 -and $dragCoalesced.missed -eq 0 -and $dragCoalesced.status -eq "DIAGNOSTIC") "Coalesced G1 pointer step should stay DIAGNOSTIC"
Assert-ReplayResult ($dragCoalesced.max_error_px.wire_error_px -eq 0.5 -and $dragCoalesced.inputs_sharing_paint -gt 0) "Incorrect geometry or merging"
$dragMissedTail = Measure-NorelReplay -Rows @(New-TestTrace "G1" 720) -Hz 120
Assert-ReplayResult ($dragMissedTail.missed -eq 1 -and $dragMissedTail.status -eq "INVALID") "Missing final G1 pointer step was not detected"
$lateLast = @(New-TestTrace "G1")
$lastInput = $lateLast | Where-Object { $_.kind -eq "input" } | Select-Object -Last 1
$lastInput.us = 3006000
foreach ($row in $lateLast) {
    if ($row.kind -eq "paint" -and [long]$row.us -eq 3000000 -and [int]$row.seq -eq 720) { $row.us = 3007000 }
}
$lateRes = Measure-NorelReplay -Rows $lateLast -Hz 120
Assert-ReplayResult ($lateRes.status -eq "DIAGNOSTIC") "In-window step arriving slightly past end should not trip outside-input-window"
$liteRows = @(New-TestTrace "G1")
foreach ($row in $liteRows) {
    $row.detailed = "false"
    if ($row.kind -eq "paint") { $row.node_error_px = $row.wire_error_px = "" }
}
$lite = Measure-NorelReplay -Rows $liteRows -Hz 120
Assert-ReplayResult ($lite.status -eq "DIAGNOSTIC" -and $null -eq $lite.max_error_px.node_error_px) "Lite should omit geometry"
foreach ($stress in @(@("S4","S1"), @("G4","G1"), @("G4Fit","G1"))) {
    $stressRows = @(New-TestTrace $stress[1])
    foreach ($r in $stressRows) { $r.scenario = $stress[0] }
    $stressRes = Measure-NorelReplay -Rows $stressRows -Hz 120
    Assert-ReplayResult ($stressRes.status -eq "DIAGNOSTIC" -and $stressRes.scenario -eq $stress[0]) "Stress scenario $($stress[0]) failed"
}
$ids = foreach ($backend in "fast","pre") {
    foreach ($hz in 60,120) {
        & (Join-Path $PSScriptRoot "bench_interactions.ps1") -List -Backend $backend -Hz $hz -Preset all
    }
}
Assert-ReplayResult ($ids.Count -eq 96 -and ($ids.case_id | Sort-Object -Unique).Count -eq 96) "Missing performance cases"
$visual = Join-Path $PSScriptRoot "bench_visuals.ps1"
$shots = @(& $visual -List -Batch V0 -Backend fast
    & $visual -List -Batch V0 -Backend pre
    & $visual -List -Batch V1
    & $visual -List -Batch V2)
Assert-ReplayResult ($shots.Count -eq 136 -and ($shots.case_id | Sort-Object -Unique).Count -eq 136) "Missing visual cases"
Assert-ReplayResult ((& $visual -List -Preset precision,ceramic).Count -eq 4) "Wrong pilot"
Assert-ReplayResult ((& $visual -List).Count -eq 16) "Wrong defaults"
Write-Output "PASS: synthetic stall, invalid input, C1 pauses, G1 geometry, 96 performance + 136 visual cases"
