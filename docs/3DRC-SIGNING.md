# Verified Windows publisher signing

Signing is prepared but not enabled. The published 0.5.1 prerelease remains
unsigned. No code-signing certificate with a private key was found locally.
The intended individual publisher is **Reid T. Powell**, subject to the exact
legal name Microsoft validates. Signing proves publisher identity and file
integrity; it does not make this an official TAMU or upstream Meetily product.

## Account setup that the publisher must complete

1. Create or use a **paid personal Azure subscription with Individual billing**.
   Free, trial, and sponsored subscriptions do not qualify for Artifact Signing.
   Review the subscription and signing-service charges before creating resources.
2. Follow Microsoft's setup guide to create an Artifact Signing account, complete
   **individual identity validation**, and create a **Public Trust** certificate
   profile. Identity verification is completed in the Azure portal by the owner.
   The certificate publishes the validated legal publisher identity.
3. Grant the account being used to sign the **Artifact Signing Certificate
   Profile Signer** role for that profile. Use your personal subscription and
   signing profile; institutional signing requires separate institutional approval.
4. Install Microsoft's Artifact Signing Client Tools and Azure CLI. Sign in to
   the approved personal Azure account and select the intended subscription.
   The example metadata enables Azure CLI authentication only.

Microsoft currently describes Artifact Signing as approximately $9.99/month.
Check current pricing, regional eligibility, and identity requirements before
purchase. A new signature can still receive SmartScreen reputation warnings.

References: [Microsoft signing options](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options),
[account and identity setup](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart),
[supported subscriptions](https://learn.microsoft.com/en-us/azure/artifact-signing/faq),
[SignTool integration](https://learn.microsoft.com/en-us/azure/artifact-signing/how-to-signing-integrations).

## Prepare the local configuration

Copy `installer/signing.example.json` to `installer/signing.local.json`, and
`installer/artifact-metadata.example.json` to `installer/artifact-metadata.local.json`.
The local files are ignored by Git and are never packaged. Fill in the actual
validated publisher, x64 SignTool and client DLL paths, metadata file path,
signing-account name, certificate-profile name and account's regional endpoint.
The sample endpoint is East US; it must match the actual account region.
Do not put private keys, PFX passwords, Azure client secrets, or access tokens
in either file. Authentication stays in the Azure credential tooling.

An existing public code-signing certificate can alternatively use
`mode: "certificate-store"` and its exact CurrentUser/My certificate thumbprint.
The helper requires its private-key access, correct publisher, code-signing EKU,
unexpired validity, trusted signature and timestamp. It never installs a root
certificate or creates a self-signed identity.

## Build a signed installer

After the regular release build, run:

```powershell
python installer/build-windows.py --signing-config installer/signing.local.json
```

The signed build uses `release-artifacts/signed/` by default. It signs staged
copies of Meetily and llama-helper, then creates a signed NSIS uninstaller and
signs the finished setup executable. Third-party executables retain their
original bytes and signatures. Payload hashes are generated after inner signing;
setup checksums are generated after outer signing. A signing failure stops the
build. The existing unsigned release is not replaced automatically.

Before publishing, verify publisher and timestamp on the installed app, helper,
uninstaller and setup; repeat the isolated install/uninstall and privacy checks.
Publish a new release with its new hashes only after all checks pass. Account
creation, identity verification and real production signing have not been run
as part of preparing this integration.

Local integration checks passed: verification of an existing Microsoft-signed
and timestamped executable; rejection of a different publisher and missing
signing configuration; command-path quoting and metacharacter rejection; and
an NSIS uninstaller hook with spaces in its paths using a mock signer. A failed
mock signer stopped NSIS compilation. The verification checks left the fixture's
bytes unchanged. These checks do not substitute for a real signed-release test.
