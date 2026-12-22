# Publishing to winget

The package is not in winget yet. `rust/tools/New-WingetManifest.ps1` prepares the
manifest from a published release, so no manifest that goes stale is kept in this
repository.

```powershell
pwsh -File rust/tools/New-WingetManifest.ps1 -Version 0.17.1 -OutputDirectory .\winget
```

The script downloads the MSI of the release tag, checks it against `SHA256SUMS`, reads
the product and upgrade codes from it, writes the three manifest files (schema 1.28)
and runs `winget validate`. It installs and submits nothing.

- Package identifier: `GredesCerber.ClaudeMascot`. It cannot be renamed casually once
  accepted.
- The MSI is a WiX package (`InstallerType: wix`). It installs per user, but Windows
  records it under `HKLM`, so winget sees a machine-wide install. The manifest therefore
  leaves `Scope` out: with `Scope: user`, winget would refuse to upgrade it.
- WiX creates a new product code for every build. Never copy it from an older manifest.

## First submission (by the owner)

1. Generate the manifest for the latest release.
2. Test it on a clean machine: run the **Winget manifest check** workflow (Actions). It
   installs, launches, upgrades and uninstalls the release through winget and attaches the
   manifest to the run. Testing on a computer that already has the app would touch that
   copy.
3. Open a pull request in
   [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) that adds only this
   folder, titled `New package: GredesCerber.ClaudeMascot version <version>`, and sign
   Microsoft's contributor agreement when the bot asks.

After it is accepted, each new release needs an update pull request there. A release
workflow step can open it, but needs a token with access to a fork of `winget-pkgs`;
that is a separate decision. The app also updates itself, so the winget version may
lag behind the installed one; `RequireExplicitUpgrade` therefore keeps it out of
`winget upgrade --all`.
