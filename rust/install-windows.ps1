# Claude Mascot for Windows 10/11 (x64): download, check and install the MSI of the
# newest release for the current user. No administrator rights. Again: the newest
# version over the old one, settings stay.
#
#   powershell -c "irm https://raw.githubusercontent.com/GredesCerber/claude-mascot/main/rust/install-windows.ps1 | iex"
#
# The same line works in cmd and in PowerShell. Remove it again: Windows Settings > Apps.
# Only plain ASCII here, and nothing that Windows PowerShell 5.1 does not know.

# A block of its own: it leaves nothing behind in the window of the user, and
# nothing runs if the download of this script broke off.
& {
    $ErrorActionPreference = 'Stop'
    # The progress bar makes downloads in Windows PowerShell many times slower.
    $ProgressPreference = 'SilentlyContinue'

    # Tests give a folder instead of the release.
    $from = $env:CLAUDE_MASCOT_FROM
    if (!$from) { $from = 'https://github.com/GredesCerber/claude-mascot/releases/latest/download' }

    function Stop-Install([string]$why) { throw "Claude Mascot is not installed: $why" }

    function Get-ReleaseFile([string]$name) {
        $target = Join-Path $work $name
        try {
            if ($from -like 'https://*') {
                Invoke-WebRequest -UseBasicParsing -TimeoutSec 300 -Uri "$from/$name" -OutFile $target
            } else {
                Copy-Item -LiteralPath (Join-Path $from $name) -Destination $target
            }
        } catch { Stop-Install "could not download $name. $($_.Exception.Message)" }
        return $target
    }

    # Get-FileHash is missing in some windows that were started from PowerShell 7.
    function Get-Sha256([IO.Stream]$stream) {
        $sha = [Security.Cryptography.SHA256]::Create()
        try { return [BitConverter]::ToString($sha.ComputeHash($stream)).Replace('-', '').ToLowerInvariant() }
        finally { $sha.Dispose() }
    }

    function Get-InstalledSha256 {
        if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { return '' }
        $stream = New-Object IO.FileStream($exe, 'Open', 'Read', 'ReadWrite, Delete')
        try { return Get-Sha256 $stream } finally { $stream.Dispose() }
    }

    function Get-RunningPet {
        Get-Process -Name claude-mascot -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe }
    }

    # Ask it to quit, like its own menu does. Never by force.
    function Close-RunningPet {
        $running = @(Get-RunningPet)
        if (!$running) { return }
        Write-Host 'Closing the running Claude Mascot...'
        foreach ($pet in $running) {
            Start-Process "$env:SystemRoot\System32\taskkill.exe" -ArgumentList "/PID $($pet.Id)" -WindowStyle Hidden -Wait
        }
        foreach ($pet in $running) {
            if (!$pet.WaitForExit(10000)) { Stop-Install 'it is still running. Quit it with a right click on a pet, then try again.' }
        }
    }

    function Start-Pet {
        $me = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
        if ($me.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
            # From here it would run with the rights of the administrator.
            Write-Host 'Start it from the Start menu: Claude Mascot Rust.'
        } else {
            Start-Process $exe -WorkingDirectory $folder
            Write-Host 'Right-click a pet or the tray icon for the menu.'
        }
    }

    if ($env:OS -ne 'Windows_NT') { Stop-Install 'this is not Windows.' }
    if (![Environment]::Is64BitOperatingSystem) { Stop-Install 'it needs 64-bit Windows.' }

    $folder = Join-Path $env:LOCALAPPDATA 'claude-mascot-rust'
    $exe = Join-Path $folder 'claude-mascot.exe'
    if ((Test-Path -LiteralPath $exe) -and !(Test-Path -LiteralPath (Join-Path $folder 'install-mode-msi.marker'))) {
        Stop-Install "there is a portable copy in $folder. It updates itself; to change to the installer, run Uninstall.ps1 there first."
    }

    $work = Join-Path ([IO.Path]::GetTempPath()) "claude-mascot-$([Guid]::NewGuid())"
    $null = New-Item -ItemType Directory -Path $work
    $package = $null
    try {
        # Exactly one installer and one program have to be in the list.
        $sums = @([IO.File]::ReadAllLines((Get-ReleaseFile 'SHA256SUMS')))
        $msi = @($sums | Where-Object { $_ -cmatch '^[0-9a-f]{64}  claude-mascot-\d+\.\d+\.\d+-x64\.msi$' })
        $program = @($sums | Where-Object { $_ -cmatch '^[0-9a-f]{64}  claude-mascot-windows-x64\.exe$' })
        if ($msi.Count -ne 1 -or $program.Count -ne 1) { Stop-Install 'the list of checksums is not as expected.' }
        $msiSha, $msiName = $msi[0] -split '  '
        $programSha = $program[0].Substring(0, 64)
        $version = $msiName -replace '^claude-mascot-|-x64\.msi$', ''

        if ((Get-InstalledSha256) -eq $programSha) {
            Write-Host "Claude Mascot $version is installed already, it is the newest version."
            Start-Pet
            return
        }

        Write-Host "Downloading Claude Mascot $version..."
        $file = Get-ReleaseFile $msiName
        # Held open: nobody can change the file between the check and the installation.
        $package = New-Object IO.FileStream($file, 'Open', 'Read', 'Read')
        if ((Get-Sha256 $package) -ne $msiSha) { Stop-Install 'the download is damaged (SHA-256).' }

        Close-RunningPet
        Write-Host 'Installing...'
        $log = Join-Path ([IO.Path]::GetTempPath()) 'claude-mascot-install.log'
        $installer = Start-Process "$env:SystemRoot\System32\msiexec.exe" -Wait -PassThru `
            -ArgumentList "/i `"$file`" /qn /norestart /L*v `"$log`""
        switch ($installer.ExitCode) {
            0 { }
            3010 { }
            1618 { Stop-Install 'Windows is installing something else. Try again when that is done.' }
            default { Stop-Install "Windows Installer says $_. A newer version may be there already. Log: $log" }
        }
        if ((Get-InstalledSha256) -ne $programSha) {
            if ($installer.ExitCode -eq 3010) { Stop-Install 'restart Windows to finish.' }
            Stop-Install "the installed program is not the one of the release. Remove Claude Mascot Rust in Windows Settings > Apps, then try again. Log: $log"
        }
        Write-Host "Claude Mascot $version is installed."
        Start-Pet
    } finally {
        if ($package) { $package.Dispose() }
        Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    }
}
