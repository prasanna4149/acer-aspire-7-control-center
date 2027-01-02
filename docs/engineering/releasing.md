# Releasing

The app is built on GitHub, only when someone starts it by hand, and installed from the release page.

## Make a release
1. Raise the version in `package.json` and `src-tauri/Cargo.toml`, then run `npm install` and `cargo check`, which
   write it to the two lock files.
2. Write `docs/releases/<version>.md`: what is new, for the person who installs it.
3. Merge that into `main`.
4. GitHub > **Actions** > **Release** > **Run workflow**. Tick "draft" to install and try it before it is published.

npm packages, Rust packages and compiled Rust parts are kept between runs on `main`, also when the version changes. The
first run, a new Rust version, or a week without a run starts without them and takes longer. Nothing is published unless every step passes:

| Job | What |
|---|---|
| version | both files have the same version, the notes exist, the release does not exist yet, the branch is `main` |
| check | types, tests, formatting and lint of the interface and the backend |
| audit | known security problems in the shipped packages (`cargo-audit`, `npm audit`). A package that is only no longer maintained gives a warning |
| build | builds and signs; installs it on a clean Windows, starts it on sample data, removes it again |
| publish | makes the tag `v<version>` and the release. The only job that may write |

A release has the installer, `ControlCenter.cer` and `SHA256SUMS.txt`. Steps to install are in
[releases/install.md](../releases/install.md), which is added to the notes of each release.

## winget
0.4.0 was [sent in](https://github.com/microsoft/winget-pkgs/pull/525815) on 2 January 2027 and is not accepted yet. `packaging/winget/` has the three manifests (schema 1.12.0) with `{version}` and `{sha256}` left open. After a release is
**published** (a draft has no public address):
1. Download `ControlCenter-<version>-setup.exe` from the release page, and compare it with `SHA256SUMS.txt`.
2. `powershell -ExecutionPolicy Bypass -File packaging\winget\fill.ps1 -Version <version> -Installer <the file>`. It checks the name and the
   signature, fills in both values, and runs `winget validate`. The result is in `packaging/winget/out/` (not in git).
   It refuses to overwrite an existing output folder for that version.
3. Send that folder as a pull request to [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs), by hand, one version each time.
   The name `prasanna4149.ControlCenter` cannot easily be changed after the first one.

| winget needs | State |
|---|---|
| type, scope | NSIS (`nullsoft`), for the whole computer, asks for admin rights itself |
| silent install | `/S`, known to winget for this type. The release workflow installs and removes it that way. All our messages answer themselves |
| name in Windows | key and name `Control Center`. The old app is "Control Center 3.0 Package ...", under another key |
| an installer that works without the old app | It installs without error, also on another computer, but is then **not complete**: no `InsydeDCHU.dll`, so no temperatures or controls. A silent install does not say so; `InstallationNotes` does |

It may be refused or held up: Microsoft does not know our certificate, so SmartScreen or Defender may stop it in their tests, and the
app is for one laptop and needs another program first. The first pull request says both.

## The vendor files
`InsydeDCHU.dll` and the two driver packages are not in git. The owner has permission to ship them (2 January 2027).

| Installer built | What is in it |
|---|---|
| on a computer with the files in `vendor/` (`npm run tauri build`) | the DLL and both drivers. It installs a driver only on this model, and only when one is missing. Not yet tried on a clean Windows |
| on GitHub (the Release workflow) | neither: GitHub does not have the files. The old Control Center is still needed |

Without a DLL of its own, the installer copies one from `C:\Program Files (x86)\ControlCenter\DCHU\`, where the old app keeps it. That copy has the same code as the one in
`vendor/` and is signed by Clevo [tested, 1 Jan 2027]. The copies in the driver folder and one folder up lack
`SetDCHU_DataEx`, so they cannot be used.

An update keeps a working copy if the old app is gone. After removing both apps, the old one has to be installed
first, or the file copied by hand.

## What the installer also does
- Warns on another laptop model, and goes on: the app only shows readings there.
- Makes the two tasks that switch the NVIDIA GPU without a question. Removing the app removes them.
  If a different task already uses either name, the helper leaves both alone; the app falls back to asking for permission.

## Signing
Free, with an own certificate: `CN=Control Center (self-signed)`, valid until 1 January 2032, thumbprint
`4AF2D05665EA316008410FFF0CA8374A8435665D`. It proves that a file came from this project and was not changed.
It does **not** stop the Windows warnings, because Microsoft does not know it.

| Where | What |
|---|---|
| GitHub secrets `SIGNING_CERTIFICATE`, `SIGNING_PASSWORD` | the private part, as PFX in Base64 |
| Certificates of the owner's Windows account ("Personal") | the same, as a backup |
| `signing/ControlCenter.cer` | the public part; the build stops if it does not match |

Each file also gets a time stamp, so it stays valid after the certificate ends.

**To remove the "unknown publisher" text on your own laptop**, trust the certificate once, in PowerShell as admin:
```powershell
Import-Certificate .\ControlCenter.cer -CertStoreLocation Cert:\LocalMachine\Root
Import-Certificate .\ControlCenter.cer -CertStoreLocation Cert:\LocalMachine\TrustedPublisher
```
Windows then trusts everything signed with that key, so keep the secret safe. SmartScreen may still ask for a file
downloaded with a browser. To undo it, delete the certificate in `certlm.msc`.

Without warnings for everyone, two ways are left: SignPath Foundation, free but only for public open-source projects,
or a paid certificate or service.
