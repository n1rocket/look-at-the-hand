# Code signing policy

**Current distribution.** The Windows installer and portable EXE in 0.2.2 are unsigned. The universal Mac app is ad hoc signed. Its PKG and DMG have no Developer ID signature and Apple has not notarized them. The Windows test job discards its self-signed MSIX and certificate. Neither is included in release downloads. Check the notes of each release before installing.

**Responsibility.** [Armando Bueno](https://github.com/n1rocket) maintains the repository, reviews contributions and approves signing requests. External contributions require maintainer review. Review source, dependencies, packaging scripts and workflow changes before requesting a signature. Use multi-factor authentication on GitHub and signing services. See our [privacy statement](../PRIVACY.md) and [security reporting instructions](../SECURITY.md).

## Preparing a distribution

[Desktop](https://github.com/n1rocket/look-at-the-hand/blob/master/.github/workflows/desktop.yml) runs without publisher credentials. [Prepare distribution](https://github.com/n1rocket/look-at-the-hand/blob/master/.github/workflows/distribution.yml) is a separate manual workflow restricted to `master`. It can prepare a Store package, signed Windows downloads, or notarized macOS downloads. It has read access to code and Actions and cannot publish releases. It never runs on pull requests. Artifacts of public workflows are accessible to signed-in readers. Keep confidential builds in a private environment outside public Actions artifacts. There is no automatic send to Microsoft, SignPath or Apple.

1. Review the intended commit and wait for **Desktop** to pass. Check that the job SHA matches the revision being released. A manual signing job rebuilds from source without sharing a build cache with pull requests.
2. Before enabling signing, configure the corresponding GitHub environment to allow only the release branch. Use required reviewers when supported. Keep secrets in the named environment, outside the repository files. If those controls are unavailable, leave credentials unset. A manual run with credentials sends the selected binaries to the relevant provider for processing.
3. Download the result from the successful job, confirm its source commit again and recheck signatures. Use signed packages only from the successful final output. Discard intermediate artifacts. Generate release checksums over the exact final bytes, including any Apple tickets, before publishing from a matching tag. Do not mix unsigned and signed copies of a file.

## Windows

[MSIX for Partner Center](windows-store.md) uses the registered Store identity. The Microsoft Store signs the certified package for Store delivery. That signature does not cover the separately distributed EXE.

### Preparing a SignPath Foundation application

There is no active sponsorship or certificate. Read the [eligibility and operating conditions](https://signpath.org/terms) before [applying](https://signpath.org/apply). Prepare the public source URL, license, download page, published history, CI evidence, maintainer roles and privacy statement. Provide real adoption and maintenance evidence. Approval is discretionary.

- Review third-party terms before applying. Our code is MIT. Slint currently ships under the [royalty-free desktop license](credits.md). Ask the Foundation to review eligibility, including the treatment of Slint's licensing options. Do not represent all dependencies as MIT or change their license without review.
- After acceptance, add the Foundation's exact required attribution and signing scope to this policy and link it from the download page for each signed release. The certificate identifies the Foundation as publisher.
- Configure [GitHub origin verification](https://docs.signpath.io/trusted-build-systems/github) for this repository and restrict signing to reviewed commits on `master`, hosted runners, this workflow and a policy requiring manual approval. Give the submitter no approval authority.
- Set up the [components](https://github.com/n1rocket/look-at-the-hand/blob/master/scripts/signpath/components.xml) and [setup](https://github.com/n1rocket/look-at-the-hand/blob/master/scripts/signpath/setup.xml) artifact configurations with the respective slugs `components` and `setup`. The top level of each artifact is the ZIP uploaded by GitHub Actions.
- In the `signpath` environment configure secret `SIGNPATH_API_TOKEN` and variables `SIGNPATH_ORGANIZATION_ID`, `SIGNPATH_PROJECT`, `SIGNPATH_POLICY` and `SIGNPATH_SIGNER`. The last is the complete, independently confirmed certificate subject in Windows format.
- Run **Prepare distribution → signpath**. Approve the application and uninstaller together, then approve Setup after the signed components have been embedded. Both requests wait up to 20 minutes for approval. Windows checks the certificate subject, timestamp, trust, installed program and uninstaller. The final artifact is `windows-authenticode`. The portable ZIP contains the signed executable. Its outer ZIP is verified by checksum.

## macOS

Use an [Apple Developer ID](https://developer.apple.com/help/account/certificates/create-developer-id-certificates) team authorized for this app. A free Apple account and an ad hoc signature cannot perform [notarization](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution).

For a manual run configure the `developer-id` environment.

| Setting | Value |
| --- | --- |
| Variables `APPLE_APP_IDENTITY` and `APPLE_INSTALLER_IDENTITY` | Full certificate names starting with `Developer ID Application` and `Developer ID Installer`, with the same account name and team ID |
| Secret `APPLE_CERTIFICATES_P12` | Base64 of a password-protected PKCS#12 export of those two identities and private keys |
| Secret `APPLE_CERTIFICATES_PASSWORD` | Password for the export |
| Secret `APPLE_API_KEY_P8` | Base64 of the App Store Connect team API private key authorized for notarization |
| Secrets `APPLE_KEY_ID` and `APPLE_ISSUER_ID` | Corresponding key ID and issuer UUID |

**Prepare distribution → apple** builds and tests the universal app before importing credentials into a temporary keychain. It signs the app with hardened runtime and a secure timestamp. Apple must accept the app, installer and disk image. The job staples and validates each ticket, rebuilds the ZIP with the stapled app, checks Gatekeeper and compares the installed executable. Only a complete run produces `macos-notarized`. Cleanup removes the temporary keychain and credential files.

On a Mac with both identities already in the keychain, use a local profile created with `xcrun notarytool store-credentials`. Set `APPLE_APP_IDENTITY`, `APPLE_INSTALLER_IDENTITY` and `APPLE_NOTARY_PROFILE` in the shell. Run `bash scripts/package-macos.sh` and then `bash scripts/distribute-macos.sh --notarize`. The signed outputs go to `dist/notarized/`. Use only the results of a successful run. The ordinary packaging command continues to work without an Apple account.
