param([switch]$RemoveSettings)
$ErrorActionPreference = 'Stop'
$destination = [IO.Path]::GetFullPath((Join-Path $env:LOCALAPPDATA 'claude-mascot-rust'))
$expectedParent = [IO.Path]::GetFullPath($env:LOCALAPPDATA).TrimEnd('\') + '\'
if (-not $destination.StartsWith($expectedParent,[StringComparison]::OrdinalIgnoreCase) -or [IO.Path]::GetFileName($destination) -ne 'claude-mascot-rust') { throw 'Unexpected installation directory' }
$marker = Join-Path $destination 'install-mode-msi.marker'
if (Test-Path -LiteralPath $marker -PathType Leaf) {
    throw 'This directory is owned by the MSI installation. Uninstall it through Windows Settings or Apps & Features.'
}

$exe = Join-Path $destination 'claude-mascot.exe'
$uninstaller = Join-Path $destination 'Uninstall.ps1'
$matchingProcesses = @(Get-Process -Name claude-mascot -ErrorAction SilentlyContinue | Where-Object {
    try { [IO.Path]::GetFullPath($_.Path).Equals($exe, [StringComparison]::OrdinalIgnoreCase) } catch { $false }
})
# Ask it to quit, like Exit in its menu does. Only its hidden tray window may be asked: a pet
# that is told to close goes away for good, and the others stay. The same as in install-windows.ps1.
if ($matchingProcesses.Count) {
    try {
        Add-Type -Namespace ClaudeMascot -Name Tray -MemberDefinition @'
[DllImport("user32.dll", CharSet = CharSet.Unicode)]
public static extern IntPtr FindWindowW(string type, string title);
[DllImport("user32.dll")]
public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
[DllImport("user32.dll")]
public static extern bool PostMessageW(IntPtr window, uint message, IntPtr a, IntPtr b);
'@
        $tray = [ClaudeMascot.Tray]::FindWindowW('claude-mascot-tray', 'Local\ClaudeMascotRust-v1')
        $owner = [uint32]0
        $null = [ClaudeMascot.Tray]::GetWindowThreadProcessId($tray, [ref]$owner)
        if ($matchingProcesses.Id -contains $owner) {
            $close = 0x10
            $null = [ClaudeMascot.Tray]::PostMessageW($tray, $close, [IntPtr]::Zero, [IntPtr]::Zero)
        }
    } catch { }
}
foreach ($process in $matchingProcesses) {
    try {
        if (-not $process.WaitForExit(5000)) { Stop-Process -Id $process.Id -Force -ErrorAction Stop }
    } catch {
        if (Get-Process -Id $process.Id -ErrorAction SilentlyContinue) { throw "Could not stop Claude Mascot process $($process.Id): $_" }
    }
}

$runPath = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$runEntry = Get-ItemProperty -LiteralPath $runPath -Name ClaudeMascotRust -ErrorAction SilentlyContinue
if ($null -ne $runEntry) {
    $runCommand = [string]$runEntry.ClaudeMascotRust
    $match = [regex]::Match($runCommand, '^\s*"(?<exe>[^"]+)"(?:\s|$)')
    if ($match.Success -and [IO.Path]::GetFullPath($match.Groups['exe'].Value).Equals($exe, [StringComparison]::OrdinalIgnoreCase)) {
        Remove-ItemProperty -LiteralPath $runPath -Name ClaudeMascotRust -ErrorAction Stop
    }
}

function Test-ShortcutTarget($ShortcutPath, $ExpectedTarget) {
    try {
        $link = $shell.CreateShortcut($ShortcutPath)
        return [IO.Path]::GetFullPath($link.TargetPath).Equals($ExpectedTarget, [StringComparison]::OrdinalIgnoreCase)
    } catch {
        return $false
    }
}

$shell = New-Object -ComObject WScript.Shell
$desktop = [Environment]::GetFolderPath('Desktop')
$programs = [Environment]::GetFolderPath('Programs')
foreach ($folder in @($desktop, $programs)) {
    $shortcut = Join-Path $folder 'Claude Mascot Rust.lnk'
    if ((Test-Path -LiteralPath $shortcut -PathType Leaf) -and (Test-ShortcutTarget $shortcut $exe)) {
        Remove-Item -LiteralPath $shortcut -Force
    }
}
# Accept shortcuts from current and legacy installations; verify their targets.
foreach ($name in @('Uninstall Claude Mascot Rust.lnk', 'Удалить Claude Mascot Rust.lnk')) {
    $uninstallShortcut = Join-Path $programs $name
    if (Test-Path -LiteralPath $uninstallShortcut -PathType Leaf) {
        try {
            $link = $shell.CreateShortcut($uninstallShortcut)
            $fileArg = [regex]::Match([string]$link.Arguments, '(?i)(?:^|\s)-File\s+"(?<path>[^"]+)"(?:\s|$)')
            if ($fileArg.Success -and [IO.Path]::GetFullPath($fileArg.Groups['path'].Value).Equals($uninstaller, [StringComparison]::OrdinalIgnoreCase)) {
                Remove-Item -LiteralPath $uninstallShortcut -Force
            }
        } catch { }
    }
}
foreach ($file in @($exe, $uninstaller)) {
    if (Test-Path -LiteralPath $file -PathType Leaf) { Remove-Item -LiteralPath $file -Force }
}
if ($RemoveSettings) {
    foreach ($name in @('settings.json', 'last-error.log')) {
        $file = Join-Path $destination $name
        if (Test-Path -LiteralPath $file -PathType Leaf) { Remove-Item -LiteralPath $file -Force }
    }
}
if ((Test-Path -LiteralPath $destination -PathType Container) -and -not (Get-ChildItem -LiteralPath $destination -Force | Select-Object -First 1)) {
    Remove-Item -LiteralPath $destination -Force
}
Write-Host 'Rust mascot removed. Other user files and the Python version are preserved.'
