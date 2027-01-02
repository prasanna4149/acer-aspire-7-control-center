---

## How to install
**You need:** an Acer Aspire A715-79G and Windows 11. The setup file brings the vendor's DLL and drivers. This was not yet
tried on a Windows without the old Control Center.
On another laptop model the app only shows readings and changes nothing in the firmware.

1. Download **`ControlCenter-{version}-setup.exe`** under *Assets* below.
2. Open it. If Windows says **"Windows protected your PC"**, choose **More info**, then **Run anyway**. The file is signed, but
   with a free certificate that Microsoft does not know.
3. Answer **Yes** to the admin question. It may say "Unknown publisher" for the same reason.
4. Follow the steps. The app goes to `C:\Program Files\Control Center`.

The installer also:
- adds the vendor's `InsydeDCHU.dll`, and on this laptop model installs the vendor's two drivers if one is missing;
- points "Start with Windows" to this version, if you had it on. Up to 0.2.0 an update switched it off; later versions
  switch it on again when they first start, if the old Control Center is off;
- makes two Windows tasks that switch the NVIDIA GPU, so that Windows does not ask for permission each time;
- installs WebView2 from Microsoft, if Windows does not have it.

### Update
Run the newer installer over the old version. Your settings stay, they are in `%APPDATA%\ControlCenter`.

### Remove
Windows Settings > Apps > Control Center > Uninstall. The old Control Center is allowed to start again. Your settings
stay in `%APPDATA%\ControlCenter`; delete that folder if you do not want them. Set the fans to **Automatic** first.

### If it does not work
| What you see | What to do |
|---|---|
| "InsydeDCHU.dll was not found", or the drivers could not be installed | Restart Windows and run this installer again. If it stays, install the old Control Center from Acer |
| No temperatures, or "vendor library" in an error | The same |
| Settings jump back | The old app is running: Settings > **Old Control Center off** |
| Something else | Settings > **Open logs folder**: `app.log` says what the app did. It has no serial numbers, names or pressed keys |
| Fn keys show no popup | Restart Windows. The service `CCDCHUService` has to run, see `services.msc` |

## Files in this release
| File | For |
|---|---|
| `ControlCenter-{version}-setup.exe` | the installer, the only file you need |
| `ControlCenter.cer` | the public part of the signing certificate |
| `SHA256SUMS.txt` | checksums of both files |

### Check the download (optional)
In PowerShell, in the download folder:
```powershell
(Get-FileHash .\ControlCenter-{version}-setup.exe).Hash.ToLower()
(Get-AuthenticodeSignature .\ControlCenter-{version}-setup.exe).SignerCertificate.Thumbprint
```
The first has to match the checksum below. The second has to be `4AF2D05665EA316008410FFF0CA8374A8435665D`.

### Trust the certificate (optional)
This replaces "Unknown publisher" with the name of the app. In PowerShell **as admin**, in the download folder:
```powershell
Import-Certificate .\ControlCenter.cer -CertStoreLocation Cert:\LocalMachine\Root
Import-Certificate .\ControlCenter.cer -CertStoreLocation Cert:\LocalMachine\TrustedPublisher
```
Windows then trusts every program signed with this certificate. Do it only on your own laptop. To undo it, delete
"Control Center (self-signed)" from both lists in `certlm.msc`.
