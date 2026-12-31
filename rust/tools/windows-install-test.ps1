# Install and update with install-windows.ps1 like a person, in Windows PowerShell 5.1.
# Only for a throwaway machine: it installs, closes and removes Claude Mascot.
# Usage: windows-install-test.ps1 -Old FOLDER -New FOLDER
# (each with the MSI and SHA256SUMS of one version).
param([Parameter(Mandatory)][string]$Old, [Parameter(Mandatory)][string]$New)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'Only a disposable GitHub-hosted runner may run this.' }

$script = Join-Path (Split-Path $PSScriptRoot) 'install-windows.ps1'
$folder = Join-Path $env:LOCALAPPDATA 'claude-mascot-rust'
$exe = Join-Path $folder 'claude-mascot.exe'
$settings = Join-Path $folder 'settings.json'
$portable = Join-Path $env:RUNNER_TEMP 'mascot-portable.exe'
if (Test-Path -LiteralPath $exe) { throw 'Expected a machine without Claude Mascot.' }
# Settings that an earlier step of the workflow left.
if (Test-Path -LiteralPath $folder) { Remove-Item -LiteralPath $folder -Recurse }

# The same way as the line in the README, only that the script is a local file.
function Install([string]$from, [string]$expect, [bool]$works = $true) {
    $env:CLAUDE_MASCOT_FROM = $from
    $ErrorActionPreference = 'Continue'
    $said = (cmd /c "powershell -NoProfile -c `"irm '$url' | iex`" 2>&1" | Out-String)
    $code = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    Write-Host $said
    # The console breaks long lines.
    if (($said -replace '\s+', ' ') -notmatch $expect) { throw "It did not say: $expect" }
    if (($code -eq 0) -ne $works) { throw "Exit code $code" }
}
function Listed([string]$from, [string]$pattern) {
    $line = @(Get-Content (Join-Path $from 'SHA256SUMS') | Where-Object { $_ -match "^[0-9a-f]{64}  $pattern$" })
    if ($line.Count -ne 1) { throw "$pattern is not in the list of $from" }
    return $line[0]
}
function Installed([string]$from) {
    $expected = (Listed $from 'claude-mascot-windows-x64\.exe').Substring(0, 64)
    if ((Get-FileHash -LiteralPath $exe).Hash -ne $expected) { throw "The installed program is not the one in $from" }
}
function Remove-Installed {
    $code = Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall', 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall' -ErrorAction SilentlyContinue |
        Where-Object { $_.GetValue('DisplayName') -eq 'Claude Mascot Rust' } | ForEach-Object PSChildName | Select-Object -Unique
    if (@($code).Count -ne 1) { throw "Expected one installed product, found: $code" }
    $p = Start-Process msiexec.exe -ArgumentList "/x $code /qn /norestart" -Wait -PassThru
    if ($p.ExitCode -or (Test-Path -LiteralPath $exe)) { throw "Removing failed ($($p.ExitCode))" }
}

# A small web server gives the script to irm, like GitHub does.
$web = Join-Path $env:RUNNER_TEMP 'mascot-web'
$null = New-Item -ItemType Directory -Force $web
[IO.File]::WriteAllText((Join-Path $web 'install.txt'), [IO.File]::ReadAllText($script).Replace("`r`n", "`n"))
$server = Start-Process python -ArgumentList "-m http.server 8791 --bind 127.0.0.1 --directory `"$web`"" -WindowStyle Hidden -PassThru
$url = 'http://127.0.0.1:8791/install.txt'
$temp = @(Get-ChildItem ([IO.Path]::GetTempPath()) -Filter 'claude-mascot-*-*' -Directory).Count
try {
    foreach ($try in 1..50) { try { $null = Invoke-WebRequest $url; break } catch { Start-Sleep -Milliseconds 200 } }

    Write-Host '== a damaged download changes nothing'
    $bad = Join-Path $env:RUNNER_TEMP 'mascot-bad'
    Copy-Item $New $bad -Recurse
    [IO.File]::AppendAllText((Get-ChildItem $bad -Filter *.msi).FullName, 'x')
    Install $bad 'not installed: the download is damaged' $false
    if (Test-Path -LiteralPath $exe) { throw "It installed a damaged download." }

    # In sight, and hidden with "do not disturb".
    foreach ($hidden in $false, $true) {
        Write-Host "== install, then update while it runs (hidden: $hidden)"
        Install $Old 'is installed\. Start it from the Start menu'
        Installed $Old
        # Three of them: closing one pet is not closing the program.
        $three = @(1..3 | ForEach-Object { @{ id = $_; color = 14251351 } })
        @{ version = 1; paused = $hidden; auto_updates = $false; pet_appearances = $three } | ConvertTo-Json -Depth 4 | Set-Content -Encoding utf8 $settings
        $pet = Start-Process $exe -ArgumentList '--skip-update-check --pets 3' -PassThru
        Start-Sleep -Seconds 4
        if ($pet.HasExited) { throw 'The pet did not start.' }
        Install $New 'Closing the running Claude Mascot.* is installed\.'
        if (!$pet.HasExited -or $pet.ExitCode) { throw 'The pet did not quit by itself.' }
        Installed $New
        $left = @((Get-Content -Raw $settings | ConvertFrom-Json).pet_appearances).Count
        if ($left -ne 3) { throw "$left pets of 3 are left." }
        Install $New 'is installed already'
        if (!$hidden) {
            # With a running pet: it is told to start again.
            $pet = Start-Process $exe -ArgumentList '--skip-update-check --pets 3' -PassThru
            Start-Sleep -Seconds 4
            Install $Old 'Closing the running Claude Mascot.*Start it from the Start menu.*Windows Installer says 1603\. A newer version may be there' $false
            Installed $New
        }
        if (!$hidden) { Copy-Item -LiteralPath $exe $portable }
        Remove-Installed
        Remove-Item -LiteralPath $settings
    }

    Write-Host '== a portable copy is removed while it runs, all its pets are remembered'
    $null = New-Item -ItemType Directory -Force $folder
    Copy-Item -LiteralPath $portable $exe
    $uninstaller = Join-Path $folder 'Uninstall.ps1'
    Copy-Item -LiteralPath (Join-Path (Split-Path $PSScriptRoot) 'Uninstall.ps1') $uninstaller
    @{ version = 1; auto_updates = $false; pet_appearances = $three } | ConvertTo-Json -Depth 4 | Set-Content -Encoding utf8 $settings
    $pet = Start-Process $exe -ArgumentList '--skip-update-check --pets 3' -PassThru
    Start-Sleep -Seconds 4
    if ($pet.HasExited) { throw 'The portable copy did not start.' }
    powershell -NoProfile -ExecutionPolicy Bypass -File $uninstaller
    if ($LASTEXITCODE) { throw "Uninstall.ps1 failed ($LASTEXITCODE)" }
    if (!$pet.HasExited -or $pet.ExitCode) { throw 'The portable copy did not quit by itself.' }
    if ((Test-Path -LiteralPath $exe) -or (Test-Path -LiteralPath $uninstaller)) { throw 'Uninstall.ps1 left the program.' }
    $left = @((Get-Content -Raw $settings | ConvertFrom-Json).pet_appearances).Count
    if ($left -ne 3) { throw "$left pets of 3 are left." }
    Remove-Item -LiteralPath $settings

    Write-Host '== a portable copy stays as it is'
    $null = New-Item -ItemType Directory -Force $folder
    Set-Content $exe 'mine'
    Install $New 'there is a portable copy' $false
    if ((Get-Content $exe) -ne 'mine') { throw 'The portable copy was changed.' }
    Remove-Item -LiteralPath $folder -Recurse

    Write-Host '== the newest release, from GitHub'
    Install '' 'Downloading Claude Mascot \d+\.\d+\.\d+.* is installed\.'
    if (!(Test-Path -LiteralPath $exe)) { throw 'Nothing was installed from GitHub.' }
    Remove-Installed

    if (@(Get-ChildItem ([IO.Path]::GetTempPath()) -Filter 'claude-mascot-*-*' -Directory).Count -ne $temp) { throw 'It left downloads behind.' }
    Write-Host 'All good.'
} finally {
    $server | Stop-Process -ErrorAction SilentlyContinue
}
