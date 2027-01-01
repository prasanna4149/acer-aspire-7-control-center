## Install
1. Download **`ControlCenter-{version}-setup.exe`** below and open it.
2. Windows may say "Windows protected your PC", because the free certificate is not known to Microsoft.
   Choose **More info**, then **Run anyway**.
3. Allow the admin question. The app goes to `C:\Program Files\Control Center`. Your settings are kept.

**Needs:** Acer Aspire A715-79G, Windows 11, and the old Control Center installed. The installer copies
`InsydeDCHU.dll` from it, because that file belongs to the vendor and may not be published here.
Do not use this app on another laptop model.

**Update:** run the newer installer over the old one. **Remove:** Windows Settings > Apps.

### Check the download (optional)
```powershell
(Get-FileHash .\ControlCenter-{version}-setup.exe).Hash.ToLower()   # the same as below
(Get-AuthenticodeSignature .\ControlCenter-{version}-setup.exe).SignerCertificate.Thumbprint   # 4AF2D05665EA316008410FFF0CA8374A8435665D
```
