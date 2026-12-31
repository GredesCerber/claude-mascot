# Security review of the updates

Reviewed: commit `9f8a838` (version 0.19.0), 2026-12-23. The whole way of an
update was read as an attacker would: `update*.rs`, the installer and the release
workflow. Two reviewers worked apart, one on the network and the release, one on
files and processes; a third tried to refute every finding, partly by experiments
on a copy of the published program. All three, and the author of the fixes, are
AI agents working for the owner. This is no outside audit and no verdict of an
antivirus. The review of version 0.1.0, which had no updates, is in the
[archive](archive/security-review-0.1.0.md).

## What an update relies on

Everything rests on this GitHub repository. The version, the address, the size and
the SHA-256 digest come from one answer of the GitHub API over HTTPS. So the digest
proves that the file is the published one, whole and unchanged. **It does not prove
who published it**: whoever can publish a release here can ship an update. The files
carry no signature, neither of Windows nor of our own, and `SHA256SUMS` comes from
the same place.

No way was found for a stranger on the network, a pull request from a fork or
another user of the computer to put code into an update.

## Found in 0.19.0, fixed in 0.20.0

| Finding | Weight | Now |
| --- | --- | --- |
| A file beside a portable program, called like a Windows library, was loaded with it. In Downloads a web page may put one there. | medium | Libraries come from the Windows system folder only |
| An edited settings file could name another repository and agree to silent installation at once. | low | Silent installation works for the own repository only; any other is named in the question |
| The build used other people's actions by a name that can be moved. | low to medium | Every action is pinned to a commit, and CI checks it |
| A release started by hand could take a branch called like the tag; extra files of a draft stayed; an old draft became the latest release. | low | The full tag name, a comparison of the commit, an exact list of files, "latest" for the highest version only |
| For a moment between two renames there was no program in its place. | low | Replaced in one step; the old way is a fallback for a file in use |
| Some failures after the old program had quit left no pet running. | low | These checks come before it quits |
| Folders of finished updates stayed for good. | low | Removed after a day, see [updates](updates.md) |
| "Nothing found" was shown as "you have the latest version". | low | Said as it is |
| An installation that failed silently was tried again at every start. | low | The program asks first |

Each fix in the program has a test. A whole update of the portable program was also
run with the new helper in a folder of its own: an ordinary one, one while the same
program ran a second time, and one with the file swapped after its check, which was
refused and the old program started again. The helper that installs an update is a copy of
the *old* program, so the fixes in it work from the second update on.

## Checked and found sound

- HTTPS with the certificate checks of Windows, no redirects to plain HTTP. A
  redirect may lead to another host, but size and digest have to match.
- At most 1 MiB for the answer and 64 MiB for a file, whatever the server claims. A
  slow server is given up after 180 seconds.
- Only a higher stable version, checked when found, when downloaded and when
  installed. The address is built from checked parts, not taken from the answer.
- The package is locked against changes from its check until Windows Installer is
  done. A portable program is checked once more after it has been copied.
- Windows Installer is started by its full path with separate arguments. Nothing from
  the network becomes a command.
- Silent installation is off by default and exists for the MSI only.
- Pull requests from forks get a read-only token and no secrets. The job that
  publishes runs no code from the repository.

## What remains

- No signature: see above. This is the main one. Windows also warns about an
  unknown publisher.
- For a package from another repository only public marks are compared. Whoever
  chooses another source trusts it entirely.
- A program that already runs as you can replace the pet, its settings and its
  updates. Nothing here protects from that.
- Do not run the pet as administrator: it would start its helper from a folder that
  ordinary programs can write to.
- After a replacement, the portable EXE has the access rights of its folder, not
  special ones it had before.
- A new version counts as started once Windows has started it. If it fails right
  after that, the previous portable program is beside it as `mascot-backup-*.exe`;
  these copies are never removed automatically.
- A failed update of the portable program is written to a log only.
- If Windows Installer hangs, the helper waits for it without a limit: to interrupt
  it would be worse.
- `installer.log` contains the names of the computer and the user. Look through it
  before you attach it to an issue.
- `last-error.log` holds the text of the last error, or of a panic with its place in the
  source code. The text may name a file, and its path the user: look through it, too.
- Not tried: an MSI update by the new helper, a power cut during an MSI upgrade, an
  update while running as administrator, two users at once.
- The rule for libraries was tried on Windows 11 only. Windows 10 before version 1607
  does not know the linker flag, and builds with the GNU toolchain lack it. Releases
  are built with MSVC.
