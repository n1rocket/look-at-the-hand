# Windows MSIX

The application is a full-trust x64 desktop process. The MSIX manifest targets Windows 10 version 1809 or later and Windows 11. `runFullTrust` lets the Rust application draw over other windows and register shortcuts using Win32. The startup task is off by default. Windows can prevent re-enabling it after you disable it in Task Manager. Use **Settings → Apps → Startup** in that case.

## Test a local build

The [Desktop workflow](https://github.com/n1rocket/look-at-the-hand/actions/workflows/desktop.yml) tests MSIX installation in a disposable Windows session on release tags and manual Windows builds. It removes the test package and certificate before uploading desktop downloads. Pull requests skip certificate trust and installation.

For a hands-on test, [build locally](#build-locally) from a trusted checkout. Use the MSIX, public certificate and `SHA256SUMS` from the same build in `dist/msix-test`. Never distribute a private key. The test publisher is **Look at the Hand Private Test** and the package name is `LookAtTheHand.Preview`.

1. Use a disposable Windows VM or Windows Sandbox with the App Installer available. Quit any other copy first. Compare the SHA-256 hashes of both files with the values printed by the local build on the trusted machine. A checksum shipped alongside the files alone cannot identify the publisher.

   ```powershell
   Get-FileHash .\*.msix, .\*.cer -Algorithm SHA256
   Get-Content .\SHA256SUMS
   ```

2. Only on that test machine, after verifying the origin, open the CER and choose **Install Certificate → Local Machine → Place all certificates in the following store → Trusted People**. This requires an administrator and extends trust on the test machine. Never choose Trusted Root. Stop if your organization's policy prevents this.
3. Double-click the MSIX, check the displayed publisher and choose **Install**. Alternatively use `Add-AppxPackage -Path (Get-Item .\*.msix).FullName` in Windows PowerShell. Launch **Look at the Hand** from Start. Test Ctrl+Alt+H, J and K with both modifiers held. Check left and right clicks, startup opt-in and quitting from the tray.
4. Remove the preview in **Settings → Apps** and discard the VM. If reusing the test VM, remove that exact test certificate from **Local Computer → Trusted People** in `certlm.msc`, matching the thumbprint to the CER.

The signing key is disposable. Each build has a separate certificate valid for 90 days. Remove the previous preview before testing a new build with the same package version. Do not install a test certificate to use the normal Setup EXE or a Store download.

## Build locally

Use PowerShell 7, stable MSVC Rust, Visual Studio C++ tools, a Windows 10/11 SDK with MakeAppx and SignTool, and Python 3. From the repository root run

```powershell
cargo build --locked --release
./scripts/package-msix.ps1 -Mode Test
```

Look in `dist/msix-test`. The script generates a non-exportable certificate in the current user's personal store and removes it and its private key in a finally block. It never trusts a certificate on the build machine. Only the isolated Windows test step temporarily trusts the public certificate.

The [manifest](https://github.com/n1rocket/look-at-the-hand/blob/master/scripts/msix/AppxManifest.xml) has a separate preview identity. Store numbering maps Rust `major.minor.patch` to `(major + 1).minor.patch.0`. For example, 0.2.2 maps to 1.2.2.0. The Store requires a nonzero first component and reserves the final component. Increase the Rust version before submitting an update.

## Prepare a Microsoft Store submission

1. The owner registers in [Partner Center](https://storedeveloper.microsoft.com/), verifies their identity and reserves **Look at the Hand**. Check availability before committing to the display name. No public GitHub repository is needed.
2. Copy these exact values from **Product management → Product identity** to GitHub Actions repository variables. Use environment variables of the same names for a local Store build.

   | Variable | Partner Center field |
   | --- | --- |
   | `MSIX_NAME` | Package/Identity/Name |
   | `MSIX_PUBLISHER` | Package/Identity/Publisher including `CN=` |
   | `MSIX_PUBLISHER_DISPLAY_NAME` | Package/Properties/PublisherDisplayName |

3. Run **Prepare distribution → microsoft-store** from a tested `master`, or run `./scripts/package-msix.ps1 -Mode Store` after the native build. Check the generated metadata against your reserved identity. The unsigned MSIX in `msix-for-partner-center` or `dist/msix-store` is for Partner Center. The Store signs it after certification. A test certificate and preview identity do not belong in this submission.
4. Validate the candidate with the Windows App Certification Kit and test the private Store flight on a clean Windows desktop. Supply the [listing materials](https://github.com/n1rocket/look-at-the-hand/blob/master/store/README.md), age questionnaire, markets, correct publisher contact and a public HTTPS privacy URL. The [privacy text](../PRIVACY.md) must be reachable by customers without signing in.
5. For a closed beta, choose **Private audience** and select the intended Microsoft accounts before submitting. Use the private link supplied by the Store. The Store audience is independent of the source repository’s visibility.

The workflow only prepares files. It cannot reserve a name, accept terms, submit a listing or publish a release. See Microsoft's [MSIX package rules](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/app-package-requirements?pivots=store-installer-msix), [visibility settings](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/visibility-options) and [code signing options](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options).
