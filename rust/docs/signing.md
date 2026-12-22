# Code signing options

Status: downloads are unsigned; nothing has been chosen yet (issue 18). Terms and prices
were checked on 2026-12-22 and should be checked again before applying.

| Option | Cost | Publisher shown | Fit for this project |
| --- | --- | --- | --- |
| [SignPath Foundation](https://signpath.org/terms) | Free for open source | SignPath Foundation | Works with GitHub Actions; acceptance is at their discretion |
| [Certum Open Source, cloud](https://shop.certum.eu/open-source-code-signing-on-simplysign.html) | 49 EUR | "Open Source Developer" and the owner's name | No official way to sign from CI found |
| [Azure Artifact Signing](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart) | From 9.99 USD a month | The verified identity | Individual developers only from the US or Canada |

Signing does not remove the SmartScreen warning at once. Microsoft says that
[a new certificate builds reputation](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation)
over weeks and hundreds of clean installs.

## Recommendation

Apply to SignPath first and consider Certum if they refuse. Before applying:

- SignPath wants an OSI license and no proprietary code. The Rust app is MIT, but the
  original Python files in the repository root are not covered by that license. Ask
  SignPath whether that is acceptable, or plan how to separate them.
- They ask for multi-factor sign-in, a public code signing policy page, a person who
  approves every release, and a verifiable reputation.

## Where signing goes in the release workflow

`rust-release.yml` publishes what installed copies update to, so no signing step is
added until there is a real account to test it with. The order matters:

1. Build the executable and set its icon.
2. Sign the executable.
3. Build the MSI from the signed executable, then sign the MSI.
4. Run the MSI validation and the updater package test on the signed files.
5. Create the ZIP and `SHA256SUMS`, then publish.

SignPath signs an uploaded workflow artifact through its own action, so steps 2 and 3
are two signing requests, not one `signtool` command. Try it first in a workflow that
does not publish. No key goes into the repository.
