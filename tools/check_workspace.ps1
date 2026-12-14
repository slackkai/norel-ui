<#
.SYNOPSIS
    Workspace quality, policy, dual-GPUI-backend, license, and cross-target verification script.

.DESCRIPTION
    Runs the Norel Modular Suite workspace checks from the repository root
    (workspace layout with norel-design, norel-ui, norel-studio and the norel CLI,
    plus any future *-core / GPUI crates):
      1. cargo fmt --all -- --check
      2. cargo clippy --workspace --all-targets -- -D warnings
      3. cargo test --workspace, pre-backend tests and independent starter contracts
      4. Zero-syntect check across Cargo.lock and cargo tree (both GPUI backends)
      5. Zero-AGPL/GPL/LGPL/SSPL license audit across resolved dependency graphs (including patched crates)
      6. Patch policy check (if [patch.crates-io] exists, docs/PATCHES.md must exist and patches/ must stay outside [workspace.members])
      7. Dual-backend cargo check for norel-ui & norel-studio (backend-gpui-fast & backend-gpui-pre), plus explicit dual-backend norel-ui --examples audit (>= 4 examples)
      8. Zero-UI core isolation check (norel-design & *-core have zero GPUI/UI deps)
      9. Optional cross-target cargo check on zero-UI core crates if non-host rustup targets are installed

.PARAMETER AuditOnly
    Run metadata, dependency, patch and example inventory checks without compiling or executing projects.

.PARAMETER SkipFmt
    Skip cargo fmt --check.

.PARAMETER SkipClippy
    Skip cargo clippy.

.PARAMETER SkipTest
    Skip cargo test and the three independent starter checks.

.PARAMETER SkipLicenseAudit
    Skip resolved dependency AGPL/GPL/LGPL/SSPL license audit.

.PARAMETER SkipCrossTarget
    Skip optional cross-target checks even if non-host targets are installed.

.PARAMETER RequireDualBackend
    Fail unless both norel-ui and norel-studio (with backend-gpui-fast & backend-gpui-pre)
    are present in workspace Cargo.toml and pass checks.

.EXAMPLE
    pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1

.EXAMPLE
    pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1 -RequireDualBackend
#>

[CmdletBinding()]
param(
    [switch]$AuditOnly,
    [switch]$SkipFmt,
    [switch]$SkipClippy,
    [switch]$SkipTest,
    [switch]$SkipLicenseAudit,
    [switch]$SkipCrossTarget,
    [switch]$RequireDualBackend
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $false

if ($AuditOnly) {
    $SkipFmt = $SkipClippy = $SkipTest = $SkipCrossTarget = $true
}

$workspaceRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot "..")).Path
$manifestPath = Join-Path $workspaceRoot "Cargo.toml"
if (-not (Test-Path -LiteralPath $manifestPath -PathType Leaf)) {
    throw "Workspace Cargo.toml not found at: $manifestPath"
}

$results = New-Object System.Collections.Generic.List[object]

function Add-CheckResult {
    param(
        [string]$Name,
        [ValidateSet("PASS", "FAIL", "SKIP")]
        [string]$Status,
        [double]$Seconds,
        [string]$Detail
    )
    $results.Add([PSCustomObject]@{
        Status   = $Status
        Check    = $Name
        Duration = "{0:F2}s" -f $Seconds
        Detail   = $Detail
    })
}

function Invoke-LiveCommand {
    param(
        [string]$Name,
        [string]$FilePath,
        [string[]]$CommandArgs
    )
    Write-Host ""
    Write-Host ">>> [$Name] $FilePath $($CommandArgs -join ' ')" -ForegroundColor Cyan
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        & $FilePath @CommandArgs | Out-Host
        $code = $LASTEXITCODE
    }
    finally {
        $ErrorActionPreference = $prevEap
    }
    $sw.Stop()

    if ($code -eq 0) {
        Write-Host "    [PASS] $Name ($($sw.Elapsed.TotalSeconds.ToString('F2'))s)" -ForegroundColor Green
        Add-CheckResult -Name $Name -Status "PASS" -Seconds $sw.Elapsed.TotalSeconds -Detail "exit=0"
        return $true
    } else {
        Write-Host "    [FAIL] $Name (exit=$code, $($sw.Elapsed.TotalSeconds.ToString('F2'))s)" -ForegroundColor Red
        Add-CheckResult -Name $Name -Status "FAIL" -Seconds $sw.Elapsed.TotalSeconds -Detail "exit=$code"
        return $false
    }
}

function Invoke-CaptureCommand {
    param(
        [string]$FilePath,
        [string[]]$CommandArgs
    )
    $psi = [System.Diagnostics.ProcessStartInfo]::new()
    $psi.FileName = $FilePath
    $psi.UseShellExecute = $false
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.WorkingDirectory = (Get-Location).Path
    foreach ($a in $CommandArgs) {
        $psi.ArgumentList.Add($a)
    }

    $proc = [System.Diagnostics.Process]::new()
    $proc.StartInfo = $psi
    try {
        [void]$proc.Start()
        $stdoutTask = $proc.StandardOutput.ReadToEndAsync()
        $stderrTask = $proc.StandardError.ReadToEndAsync()
        $proc.WaitForExit()
        return [PSCustomObject]@{
            ExitCode = $proc.ExitCode
            StdOut   = $stdoutTask.GetAwaiter().GetResult()
            StdErr   = $stderrTask.GetAwaiter().GetResult()
        }
    }
    finally {
        $proc.Dispose()
    }
}

function Test-LinesForCrate {
    param(
        [string]$TreeText,
        [string[]]$BannedCrates
    )
    $hits = New-Object System.Collections.Generic.List[string]
    if ([string]::IsNullOrWhiteSpace($TreeText)) { return ,$hits }
    $lines = $TreeText -split "`r?`n"
    foreach ($line in $lines) {
        $trimmed = $line.Trim()
        foreach ($crate in $BannedCrates) {
            if ($trimmed -match ("^" + [regex]::Escape($crate) + "(\s|$)")) {
                if (-not $hits.Contains($trimmed)) {
                    $hits.Add($trimmed)
                }
            }
        }
    }
    return ,$hits
}

function Split-TopLevelOrBranches {
    param([string]$LicenseExpr)
    $expr = $LicenseExpr.Trim()
    while ($expr.Length -ge 2 -and $expr.StartsWith('(') -and $expr.EndsWith(')')) {
        $d = 0
        $wrapsAll = $true
        for ($i = 0; $i -lt $expr.Length - 1; $i++) {
            if ($expr[$i] -eq '(') { $d++ }
            elseif ($expr[$i] -eq ')') { $d-- }
            if ($d -eq 0) { $wrapsAll = $false; break }
        }
        if ($wrapsAll) {
            $expr = $expr.Substring(1, $expr.Length - 2).Trim()
        } else {
            break
        }
    }

    $branches = New-Object System.Collections.Generic.List[string]
    $depth = 0
    $start = 0
    $len = $expr.Length
    for ($i = 0; $i -lt $len; $i++) {
        $ch = $expr[$i]
        if ($ch -eq '(') {
            $depth++
        } elseif ($ch -eq ')') {
            if ($depth -gt 0) { $depth-- }
        } elseif ($depth -eq 0 -and ($i + 4) -le $len) {
            if ($expr.Substring($i, 4) -match '^\sOR\s$') {
                $branches.Add($expr.Substring($start, $i - $start).Trim())
                $start = $i + 4
                $i += 3
            }
        }
    }
    $tail = $expr.Substring($start).Trim()
    if (-not [string]::IsNullOrWhiteSpace($tail)) {
        $branches.Add($tail)
    }
    return ,$branches
}

function Test-MetadataLicenses {
    param(
        [string]$ScopeLabel,
        [string[]]$MetadataArgs
    )
    $errors = New-Object System.Collections.Generic.List[string]
    $checkedCount = 0

    $cmd = Invoke-CaptureCommand -FilePath "cargo" -CommandArgs $MetadataArgs
    if ($cmd.ExitCode -ne 0) {
        $errors.Add("${ScopeLabel}: cargo metadata failed ($($cmd.StdErr.Trim()))")
        return [PSCustomObject]@{ Checked = 0; Errors = $errors }
    }

    $fullMeta = $cmd.StdOut | ConvertFrom-Json
    $resolvedIds = New-Object System.Collections.Generic.HashSet[string]
    if ($null -ne $fullMeta.resolve -and $null -ne $fullMeta.resolve.nodes) {
        foreach ($node in $fullMeta.resolve.nodes) {
            [void]$resolvedIds.Add([string]$node.id)
        }
    }

    foreach ($pkg in $fullMeta.packages) {
        if ($resolvedIds.Count -gt 0 -and -not $resolvedIds.Contains([string]$pkg.id)) {
            continue
        }
        $checkedCount++
        $lic = if ($null -ne $pkg.license) { [string]$pkg.license } else { "" }
        $licFile = if ($null -ne $pkg.license_file) { [string]$pkg.license_file } else { "" }

        if ([string]::IsNullOrWhiteSpace($lic)) {
            if ([string]::IsNullOrWhiteSpace($licFile)) {
                $errors.Add("${ScopeLabel}: $($pkg.name) $($pkg.version) has no license or license_file")
            }
            continue
        }

        if ($lic -match '(?i)\b(A?GPL|LGPL|SSPL)') {
            $branches = Split-TopLevelOrBranches -LicenseExpr $lic
            $hasCleanAlternative = $false
            foreach ($branch in $branches) {
                if ($branch -notmatch '(?i)\b(A?GPL|LGPL|SSPL)') {
                    $hasCleanAlternative = $true
                    break
                }
            }
            if (-not $hasCleanAlternative) {
                $errors.Add("${ScopeLabel}: $($pkg.name) $($pkg.version) disallowed license '$lic'")
            }
        }
    }

    return [PSCustomObject]@{ Checked = $checkedCount; Errors = $errors }
}

Push-Location -LiteralPath $workspaceRoot
try {
    Write-Host "=== Norel Workspace Verification ($workspaceRoot) ===" -ForegroundColor Yellow

    # Inspect workspace metadata first
    $metaCmd = Invoke-CaptureCommand -FilePath "cargo" -CommandArgs @("metadata", "--no-deps", "--format-version", "1")
    if ($metaCmd.ExitCode -ne 0) {
        Write-Host $metaCmd.StdErr -ForegroundColor Red
        throw "cargo metadata failed with exit code $($metaCmd.ExitCode)"
    }
    $meta = $metaCmd.StdOut | ConvertFrom-Json
    $memberIds = New-Object System.Collections.Generic.HashSet[string]
    foreach ($id in $meta.workspace_members) { [void]$memberIds.Add($id) }

    $workspacePackages = @($meta.packages | Where-Object { $memberIds.Contains($_.id) })
    $workspacePackageNames = @($workspacePackages | ForEach-Object { $_.name })

    # The standalone scaffolder and design crate must not link the UI backend.
    $zeroUiCoreNames = @("norel-design", "norel")
    $corePackages = @($workspacePackages | Where-Object {
        ($zeroUiCoreNames -contains $_.name) -or ($_.name -like "*-core")
    })

    # Expected dual-backend crates in the workspace
    $expectedDualBackendNames = @("norel-ui", "norel-studio")
    $missingExpectedDual = @($expectedDualBackendNames | Where-Object { $workspacePackageNames -notcontains $_ })

    $dualBackendPackages = New-Object System.Collections.Generic.List[object]
    $uiPackagesMissingDual = New-Object System.Collections.Generic.List[string]
    foreach ($pkg in $workspacePackages) {
        $featNames = @()
        if ($null -ne $pkg.features) {
            $featNames = @($pkg.features.PSObject.Properties | ForEach-Object { $_.Name })
        }
        $hasFast = $featNames -contains "backend-gpui-fast"
        $hasPre = $featNames -contains "backend-gpui-pre"
        $depNames = @($pkg.dependencies | ForEach-Object { $_.name })
        $usesGpui = ($depNames -contains "gpui-kit") `
            -or ($depNames -contains "gpui-fast") `
            -or ($depNames -contains "gpui-pre") `
            -or ($depNames -contains "norel-ui") `
            -or ($expectedDualBackendNames -contains $pkg.name)

        if ($hasFast -and $hasPre) {
            $dualBackendPackages.Add($pkg)
        } elseif ($hasFast -or $hasPre -or $usesGpui) {
            $uiPackagesMissingDual.Add("$($pkg.name) (hasFast=$hasFast, hasPre=$hasPre)")
        }
    }

    $targetDirectory = if ($null -ne $meta.target_directory -and -not [string]::IsNullOrWhiteSpace([string]$meta.target_directory)) {
        [string]$meta.target_directory
    } else {
        Join-Path $workspaceRoot "target"
    }

    Write-Host ("Workspace packages ({0}): {1}" -f $workspacePackages.Count, ($workspacePackageNames -join ", "))
    Write-Host ("Cargo target directory: {0}" -f $targetDirectory)
    Write-Host ("Zero-UI core packages ({0}): {1}" -f $corePackages.Count, ($(if ($corePackages.Count -gt 0) { ($corePackages | ForEach-Object { $_.name }) -join ", " } else { "(none)" })))
    Write-Host ("Dual-backend packages ({0}): {1}" -f $dualBackendPackages.Count, ($(if ($dualBackendPackages.Count -gt 0) { ($dualBackendPackages | ForEach-Object { $_.name }) -join ", " } else { "(none yet)" })))

    # 1. cargo fmt --check
    if ($SkipFmt) {
        Add-CheckResult -Name "cargo fmt --check" -Status "SKIP" -Seconds 0 -Detail "Skipped via -SkipFmt"
    } else {
        [void](Invoke-LiveCommand -Name "cargo fmt --check" -FilePath "cargo" -CommandArgs @("fmt", "--all", "--", "--check"))
    }

    # 2. cargo clippy --workspace --all-targets -- -D warnings
    if ($SkipClippy) {
        Add-CheckResult -Name "cargo clippy" -Status "SKIP" -Seconds 0 -Detail "Skipped via -SkipClippy"
    } else {
        [void](Invoke-LiveCommand -Name "cargo clippy" -FilePath "cargo" -CommandArgs @("clippy", "--locked", "--workspace", "--all-targets", "--", "-D", "warnings"))
        [void](Invoke-LiveCommand -Name "clippy host without demo data" -FilePath "cargo" -CommandArgs @(
            "clippy", "--locked", "-p", "norel-ui", "--lib", "--no-default-features", "--features", "backend-gpui-fast", "--", "-D", "warnings"
        ))
    }

    # 3. cargo test --workspace
    if ($SkipTest) {
        Add-CheckResult -Name "cargo test" -Status "SKIP" -Seconds 0 -Detail "Skipped via -SkipTest"
    } else {
        [void](Invoke-LiveCommand -Name "cargo test" -FilePath "cargo" -CommandArgs @("test", "--locked", "--workspace"))
        [void](Invoke-LiveCommand -Name "test norel-ui [backend-gpui-pre]" -FilePath "cargo" -CommandArgs @(
            "test", "--locked", "-p", "norel-ui", "--no-default-features", "--features", "backend-gpui-pre"
        ))
        [void](Invoke-LiveCommand -Name "test contacts_crud state [backend-gpui-fast]" -FilePath "cargo" -CommandArgs @(
            "test", "--locked", "-p", "norel-ui", "--example", "contacts_crud"
        ))
        [void](Invoke-LiveCommand -Name "test contacts_crud state [backend-gpui-pre]" -FilePath "cargo" -CommandArgs @(
            "test", "--locked", "-p", "norel-ui", "--no-default-features", "--features", "backend-gpui-pre", "--example", "contacts_crud"
        ))
        [void](Invoke-LiveCommand -Name "test device_monitor state [backend-gpui-fast]" -FilePath "cargo" -CommandArgs @(
            "test", "--locked", "-p", "norel-ui", "--example", "device_monitor"
        ))
        [void](Invoke-LiveCommand -Name "test device_monitor state [backend-gpui-pre]" -FilePath "cargo" -CommandArgs @(
            "test", "--locked", "-p", "norel-ui", "--no-default-features", "--features", "backend-gpui-pre", "--example", "device_monitor"
        ))
        [void](Invoke-LiveCommand -Name "test pro_workbench state [backend-gpui-fast]" -FilePath "cargo" -CommandArgs @(
            "test", "--locked", "-p", "norel-ui", "--example", "pro_workbench"
        ))
        [void](Invoke-LiveCommand -Name "test pro_workbench state [backend-gpui-pre]" -FilePath "cargo" -CommandArgs @(
            "test", "--locked", "-p", "norel-ui", "--no-default-features", "--features", "backend-gpui-pre", "--example", "pro_workbench"
        ))
        [void](Invoke-LiveCommand -Name "norel registry show form-state" -FilePath "cargo" -CommandArgs @(
            "run", "--locked", "-p", "norel", "--", "registry", "show", "form-state"
        ))
        [void](Invoke-LiveCommand -Name "norel contract check docs/examples/norel.toml" -FilePath "cargo" -CommandArgs @(
            "run", "--locked", "-p", "norel", "--", "contract", "check", "docs/examples/norel.toml"
        ))

        # Each invocation owns one fresh temp directory. Share only the Cargo target cache.
        $previousTarget = $env:CARGO_TARGET_DIR
        $tempRoot = [System.IO.Path]::GetFullPath([System.IO.Path]::GetTempPath())
        $unique = "norel-starters-$([Guid]::NewGuid().ToString('N'))"
        $scratch = Join-Path $tempRoot $unique
        [void](New-Item -Path $scratch -ItemType Directory -ErrorAction Stop)
        try {
            $env:CARGO_TARGET_DIR = $targetDirectory
            foreach ($layout in "minimal", "workspace", "graph", "crud") {
                $dest = Join-Path $scratch $layout
                $generated = Invoke-LiveCommand -Name "init $layout" -FilePath "cargo" -CommandArgs @(
                    "run", "--locked", "-p", "norel", "--", "init", "--layout", $layout, $dest, "--preset", "precision"
                )
                if (-not $generated) { continue }
                $manifest = Join-Path $dest "Cargo.toml"
                if (-not $SkipFmt) {
                    [void](Invoke-LiveCommand -Name "fmt $layout" -FilePath "cargo" -CommandArgs @(
                        "fmt", "--manifest-path", $manifest, "--", "--check"
                    ))
                }
                if (-not $SkipClippy) {
                    [void](Invoke-LiveCommand -Name "clippy $layout" -FilePath "cargo" -CommandArgs @(
                        "clippy", "--offline", "--manifest-path", $manifest, "--all-targets", "--", "-D", "warnings"
                    ))
                }
                [void](Invoke-LiveCommand -Name "contract $layout" -FilePath "cargo" -CommandArgs @(
                    "run", "--offline", "--manifest-path", $manifest, "--", "--check"
                ))
            }
        } finally {
            $env:CARGO_TARGET_DIR = $previousTarget
            $resolved = (Resolve-Path -LiteralPath $scratch).Path
            if ($resolved -eq [System.IO.Path]::GetFullPath((Join-Path $tempRoot $unique)) -and
                -not ((Get-Item -LiteralPath $resolved).Attributes -band [System.IO.FileAttributes]::ReparsePoint)) {
                Remove-Item -LiteralPath $resolved -Recurse -Force
            }
        }
    }

    # 4. Zero syntect check in Cargo.lock and cargo tree
    Write-Host ""
    Write-Host ">>> [zero-syntect] Auditing Cargo.lock and cargo tree..." -ForegroundColor Cyan
    $syntectSw = [System.Diagnostics.Stopwatch]::StartNew()
    $syntectErrors = New-Object System.Collections.Generic.List[string]

    $lockPath = Join-Path $workspaceRoot "Cargo.lock"
    if (Test-Path -LiteralPath $lockPath -PathType Leaf) {
        $lockMatches = Select-String -LiteralPath $lockPath -Pattern '^\s*name\s*=\s*"syntect"'
        if ($null -ne $lockMatches -and @($lockMatches).Count -gt 0) {
            $syntectErrors.Add("Found syntect package in Cargo.lock (lines: $((@($lockMatches) | ForEach-Object { $_.LineNumber }) -join ', '))")
        }
    }

    $treeDefault = Invoke-CaptureCommand -FilePath "cargo" -CommandArgs @("tree", "--workspace", "--prefix", "none")
    if ($treeDefault.ExitCode -ne 0) {
        $syntectErrors.Add("cargo tree --workspace failed: $($treeDefault.StdErr.Trim())")
    } else {
        $hits = Test-LinesForCrate -TreeText $treeDefault.StdOut -BannedCrates @("syntect")
        if ($hits.Count -gt 0) {
            $syntectErrors.Add("syntect found in default workspace tree: $($hits -join '; ')")
        }
    }

    foreach ($pkg in $dualBackendPackages) {
        foreach ($feat in @("backend-gpui-fast", "backend-gpui-pre")) {
            $treeFeat = Invoke-CaptureCommand -FilePath "cargo" -CommandArgs @(
                "tree", "-p", $pkg.name, "--no-default-features", "--features", $feat, "--prefix", "none"
            )
            if ($treeFeat.ExitCode -ne 0) {
                $syntectErrors.Add("cargo tree -p $($pkg.name) ($feat) failed: $($treeFeat.StdErr.Trim())")
            } else {
                $hits = Test-LinesForCrate -TreeText $treeFeat.StdOut -BannedCrates @("syntect")
                if ($hits.Count -gt 0) {
                    $syntectErrors.Add("syntect found in $($pkg.name) [$feat]: $($hits -join '; ')")
                }
            }
        }
    }

    $syntectSw.Stop()
    if ($syntectErrors.Count -eq 0) {
        Write-Host "    [PASS] zero-syntect ($($syntectSw.Elapsed.TotalSeconds.ToString('F2'))s)" -ForegroundColor Green
        Add-CheckResult -Name "zero-syntect (lock + tree)" -Status "PASS" -Seconds $syntectSw.Elapsed.TotalSeconds -Detail "0 occurrences"
    } else {
        foreach ($err in $syntectErrors) { Write-Host "    $err" -ForegroundColor Red }
        Add-CheckResult -Name "zero-syntect (lock + tree)" -Status "FAIL" -Seconds $syntectSw.Elapsed.TotalSeconds -Detail ($syntectErrors -join " | ")
    }

    # 5. Zero-AGPL/GPL/LGPL/SSPL license audit
    if ($SkipLicenseAudit) {
        Add-CheckResult -Name "zero-agpl/gpl license audit" -Status "SKIP" -Seconds 0 -Detail "Skipped via -SkipLicenseAudit"
    } else {
        Write-Host ""
        Write-Host ">>> [zero-agpl-gpl] Auditing resolved crate licenses..." -ForegroundColor Cyan
        $licSw = [System.Diagnostics.Stopwatch]::StartNew()
        $licErrors = New-Object System.Collections.Generic.List[string]
        $checkedScopes = New-Object System.Collections.Generic.List[string]

        $wsLic = Test-MetadataLicenses -ScopeLabel "workspace-default" -MetadataArgs @("metadata", "--format-version", "1")
        $checkedScopes.Add("default:$($wsLic.Checked)")
        foreach ($e in $wsLic.Errors) { $licErrors.Add($e) }

        foreach ($pkg in $dualBackendPackages) {
            $preLic = Test-MetadataLicenses -ScopeLabel "$($pkg.name)[backend-gpui-pre]" -MetadataArgs @(
                "metadata", "--manifest-path", $pkg.manifest_path, "--no-default-features", "--features", "backend-gpui-pre", "--format-version", "1"
            )
            $checkedScopes.Add("$($pkg.name)-pre:$($preLic.Checked)")
            foreach ($e in $preLic.Errors) { $licErrors.Add($e) }
        }

        $licSw.Stop()
        if ($licErrors.Count -eq 0) {
            $summaryDetail = "0 disallowed ($($checkedScopes -join ', '))"
            Write-Host "    [PASS] zero-agpl-gpl ($summaryDetail, $($licSw.Elapsed.TotalSeconds.ToString('F2'))s)" -ForegroundColor Green
            Add-CheckResult -Name "zero-agpl/gpl license audit" -Status "PASS" -Seconds $licSw.Elapsed.TotalSeconds -Detail $summaryDetail
        } else {
            foreach ($err in $licErrors) { Write-Host "    $err" -ForegroundColor Red }
            Add-CheckResult -Name "zero-agpl/gpl license audit" -Status "FAIL" -Seconds $licSw.Elapsed.TotalSeconds -Detail ($licErrors -join " | ")
        }
    }

    # 6. Patch policy audit ([patch.crates-io] -> docs/PATCHES.md + patches/ isolated from workspace.members)
    Write-Host ""
    Write-Host ">>> [patch-policy] Auditing [patch.crates-io] governance..." -ForegroundColor Cyan
    $patchSw = [System.Diagnostics.Stopwatch]::StartNew()
    $patchErrors = New-Object System.Collections.Generic.List[string]
    $manifestRaw = Get-Content -LiteralPath $manifestPath -Raw
    $hasPatchSection = $manifestRaw -match '(?m)^\s*\[patch\.crates-io\]\s*(#.*)?$'

    foreach ($pkg in $workspacePackages) {
        $relManifest = [System.IO.Path]::GetRelativePath($workspaceRoot, [string]$pkg.manifest_path)
        if ($relManifest -match '^(?i)patches[\\/]') {
            $patchErrors.Add("Patched upstream crate '$($pkg.name)' ($relManifest) must NOT be in [workspace.members]")
        }
    }

    if ($hasPatchSection) {
        $patchesDoc = Join-Path $workspaceRoot "docs\PATCHES.md"
        if (-not (Test-Path -LiteralPath $patchesDoc -PathType Leaf)) {
            $patchErrors.Add("Root Cargo.toml defines [patch.crates-io] but docs/PATCHES.md is missing")
        } elseif ((Get-Item -LiteralPath $patchesDoc).Length -lt 64) {
            $patchErrors.Add("docs/PATCHES.md exists but appears empty/stubbed")
        }
    }

    $patchSw.Stop()
    if ($patchErrors.Count -eq 0) {
        $patchDetail = if ($hasPatchSection) { "[patch.crates-io] active; docs/PATCHES.md present; patches/ excluded from members" } else { "0 [patch.crates-io] overrides" }
        Write-Host "    [PASS] patch-policy ($patchDetail, $($patchSw.Elapsed.TotalSeconds.ToString('F2'))s)" -ForegroundColor Green
        Add-CheckResult -Name "patch policy (docs/PATCHES.md)" -Status "PASS" -Seconds $patchSw.Elapsed.TotalSeconds -Detail $patchDetail
    } else {
        foreach ($err in $patchErrors) { Write-Host "    $err" -ForegroundColor Red }
        Add-CheckResult -Name "patch policy (docs/PATCHES.md)" -Status "FAIL" -Seconds $patchSw.Elapsed.TotalSeconds -Detail ($patchErrors -join " | ")
    }

    # 7. Dual-backend cargo check (norel-ui & norel-studio: backend-gpui-fast & backend-gpui-pre)
    if ($uiPackagesMissingDual.Count -gt 0) {
        $detail = "GPUI packages missing both backend-gpui-fast & backend-gpui-pre: $($uiPackagesMissingDual -join ', ')"
        Write-Host "    [FAIL] $detail" -ForegroundColor Red
        Add-CheckResult -Name "dual-backend feature audit" -Status "FAIL" -Seconds 0 -Detail $detail
    }

    if ($missingExpectedDual.Count -gt 0) {
        $missingList = $missingExpectedDual -join ", "
        if ($RequireDualBackend) {
            Write-Host "    [FAIL] Missing required dual-backend crate(s) in Cargo.toml: $missingList" -ForegroundColor Red
            Add-CheckResult -Name "dual-backend presence" -Status "FAIL" -Seconds 0 -Detail "Missing in Cargo.toml: $missingList"
        } else {
            Write-Host "    [SKIP] Dual-backend crate(s) not yet in Cargo.toml: $missingList" -ForegroundColor Yellow
            Add-CheckResult -Name "dual-backend presence" -Status "SKIP" -Seconds 0 -Detail "Not yet in Cargo.toml: $missingList"
        }
    }

    foreach ($pkg in $dualBackendPackages) {
        if ($AuditOnly) { continue }
        [void](Invoke-LiveCommand -Name "check $($pkg.name) [backend-gpui-fast]" -FilePath "cargo" -CommandArgs @(
            "check", "-p", $pkg.name, "--all-targets", "--no-default-features", "--features", "backend-gpui-fast"
        ))
        [void](Invoke-LiveCommand -Name "check $($pkg.name) [backend-gpui-pre]" -FilePath "cargo" -CommandArgs @(
            "check", "-p", $pkg.name, "--all-targets", "--no-default-features", "--features", "backend-gpui-pre"
        ))
    }

    # 7b. Explicit dual-backend norel-ui examples verification (>= 4 examples)
    $norelUiPkg = $dualBackendPackages | Where-Object { $_.name -eq "norel-ui" } | Select-Object -First 1
    if ($null -eq $norelUiPkg) {
        if ($RequireDualBackend) {
            Write-Host "    [FAIL] norel-ui dual-backend crate not found for examples check" -ForegroundColor Red
            Add-CheckResult -Name "norel-ui examples count (>= 4)" -Status "FAIL" -Seconds 0 -Detail "norel-ui dual-backend crate missing"
        } else {
            Write-Host "    [SKIP] norel-ui dual-backend crate not present; skipping examples checks" -ForegroundColor Yellow
            Add-CheckResult -Name "norel-ui examples count (>= 4)" -Status "SKIP" -Seconds 0 -Detail "norel-ui not present"
        }
    } else {
        Write-Host ""
        Write-Host ">>> [norel-ui-examples] Auditing foundation/norel-ui/examples/*.rs (>= 4)..." -ForegroundColor Cyan
        $exSw = [System.Diagnostics.Stopwatch]::StartNew()
        $examplesDir = Join-Path $workspaceRoot "foundation\norel-ui\examples"
        $exampleFiles = @()
        if (Test-Path -LiteralPath $examplesDir -PathType Container) {
            $exampleFiles = @(Get-ChildItem -LiteralPath $examplesDir -Filter "*.rs" -File | Sort-Object Name)
        }
        $exSw.Stop()
        if ($exampleFiles.Count -ge 4) {
            $exNames = ($exampleFiles | ForEach-Object { $_.BaseName }) -join ", "
            Write-Host "    [PASS] norel-ui-examples ($($exampleFiles.Count) examples: $exNames, $($exSw.Elapsed.TotalSeconds.ToString('F2'))s)" -ForegroundColor Green
            Add-CheckResult -Name "norel-ui examples count (>= 4)" -Status "PASS" -Seconds $exSw.Elapsed.TotalSeconds -Detail "$($exampleFiles.Count) examples ($exNames)"
        } else {
            $detail = "Expected >= 4 examples in foundation/norel-ui/examples/*.rs, found $($exampleFiles.Count)"
            Write-Host "    [FAIL] $detail" -ForegroundColor Red
            Add-CheckResult -Name "norel-ui examples count (>= 4)" -Status "FAIL" -Seconds $exSw.Elapsed.TotalSeconds -Detail $detail
        }

        if (-not $AuditOnly) {
            [void](Invoke-LiveCommand -Name "check norel-ui --examples [backend-gpui-fast]" -FilePath "cargo" -CommandArgs @(
                "check", "-p", "norel-ui", "--examples"
            ))
            [void](Invoke-LiveCommand -Name "check norel-ui --examples [backend-gpui-pre]" -FilePath "cargo" -CommandArgs @(
                "check", "-p", "norel-ui", "--no-default-features", "--features", "backend-gpui-pre", "--examples"
            ))
        }
    }

    # 8. Zero-UI core crate isolation check (norel-design, norel and *-core)
    if ($corePackages.Count -eq 0) {
        Write-Host ""
        Write-Host ">>> [zero-ui-isolation] FAIL: Expected zero-UI core crate (norel-design) not found in workspace." -ForegroundColor Red
        Add-CheckResult -Name "zero-ui core isolation" -Status "FAIL" -Seconds 0 -Detail "norel-design not found in Cargo.toml"
    } else {
        Write-Host ""
        Write-Host ">>> [zero-ui-isolation] Auditing pure-Rust core crates for zero GPUI deps..." -ForegroundColor Cyan
        $isoSw = [System.Diagnostics.Stopwatch]::StartNew()
        $bannedUi = @("gpui", "gpui-fast", "gpui-pre", "gpui-kit", "gpui-base", "gpui-component", "norel-ui")
        $isoErrors = New-Object System.Collections.Generic.List[string]

        foreach ($pkg in $corePackages) {
            $t = Invoke-CaptureCommand -FilePath "cargo" -CommandArgs @("tree", "-p", $pkg.name, "--prefix", "none")
            if ($t.ExitCode -ne 0) {
                $isoErrors.Add("$($pkg.name): cargo tree failed")
            } else {
                $hits = Test-LinesForCrate -TreeText $t.StdOut -BannedCrates $bannedUi
                if ($hits.Count -gt 0) {
                    $isoErrors.Add("$($pkg.name) pulls UI deps: $($hits -join ', ')")
                }
            }
        }
        $isoSw.Stop()
        if ($isoErrors.Count -eq 0) {
            $coreList = ($corePackages | ForEach-Object { $_.name }) -join ", "
            Write-Host "    [PASS] zero-ui-isolation ($coreList clean, $($isoSw.Elapsed.TotalSeconds.ToString('F2'))s)" -ForegroundColor Green
            Add-CheckResult -Name "zero-ui core isolation" -Status "PASS" -Seconds $isoSw.Elapsed.TotalSeconds -Detail "$coreList clean"
        } else {
            foreach ($err in $isoErrors) { Write-Host "    $err" -ForegroundColor Red }
            Add-CheckResult -Name "zero-ui core isolation" -Status "FAIL" -Seconds $isoSw.Elapsed.TotalSeconds -Detail ($isoErrors -join " | ")
        }
    }

    # 9. Optional cross-target check for zero-UI core crates if non-host rustup targets are installed
    if ($SkipCrossTarget) {
        Add-CheckResult -Name "cross-target check" -Status "SKIP" -Seconds 0 -Detail "Skipped via -SkipCrossTarget"
    } else {
        $rustcVv = Invoke-CaptureCommand -FilePath "rustc" -CommandArgs @("-vV")
        $hostTriple = ""
        if ($rustcVv.ExitCode -eq 0 -and $rustcVv.StdOut -match '(?m)^host:\s*(\S+)') {
            $hostTriple = $Matches[1].Trim()
        }
        $targetsCmd = Invoke-CaptureCommand -FilePath "rustup" -CommandArgs @("target", "list", "--installed")
        $installedTargets = @()
        if ($targetsCmd.ExitCode -eq 0) {
            $installedTargets = @($targetsCmd.StdOut -split "`r?`n" | ForEach-Object { $_.Trim() } | Where-Object { $_ -ne "" })
        }
        $nonHostTargets = @($installedTargets | Where-Object { $_ -ne $hostTriple })

        if ($nonHostTargets.Count -eq 0 -or $corePackages.Count -eq 0) {
            $note = if ($nonHostTargets.Count -eq 0) {
                "No non-host targets installed (only: $($installedTargets -join ', ')). Add e.g. 'rustup target add aarch64-linux-android'."
            } else {
                "No zero-UI core crates found."
            }
            Write-Host ""
            Write-Host ">>> [cross-target] SKIP: $note" -ForegroundColor Yellow
            Add-CheckResult -Name "cross-target check" -Status "SKIP" -Seconds 0 -Detail $note
        } else {
            foreach ($target in $nonHostTargets) {
                $pkgArgs = New-Object System.Collections.Generic.List[string]
                $pkgArgs.Add("check")
                foreach ($pkg in $corePackages) {
                    $pkgArgs.Add("-p")
                    $pkgArgs.Add($pkg.name)
                }
                $pkgArgs.Add("--target")
                $pkgArgs.Add($target)
                [void](Invoke-LiveCommand -Name "cross-check core [$target]" -FilePath "cargo" -CommandArgs $pkgArgs.ToArray())

                if ($target -eq "aarch64-linux-android" -and $null -ne $norelUiPkg) {
                    foreach ($feat in @("backend-gpui-fast", "backend-gpui-pre")) {
                        [void](Invoke-LiveCommand -Name "cross-check norel-ui [$target / $feat]" -FilePath "cargo" -CommandArgs @(
                            "check", "-p", "norel-ui", "--lib", "--no-default-features", "--features", $feat, "--target", $target
                        ))
                    }
                }
            }
        }
    }
}
finally {
    Pop-Location
}

Write-Host ""
Write-Host "=== Workspace Check Summary ===" -ForegroundColor Yellow
$results | Format-Table -AutoSize | Out-String | Write-Host

$failedCount = @($results | Where-Object { $_.Status -eq "FAIL" }).Count
if ($failedCount -gt 0) {
    Write-Host "RESULT: FAILED ($failedCount check(s) failed)." -ForegroundColor Red
    exit 1
}

Write-Host "RESULT: ALL CHECKS PASSED." -ForegroundColor Green
exit 0
