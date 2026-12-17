# iPhone install

`install-ios.ps1` waits for the `iPhone IPA` workflow, downloads the unsigned
IPA, signs it with an Apple ID and installs it on the USB-connected iPhone.

## Setup

1. Install iTunes (it provides the iPhone USB driver) and trust the computer on
   the phone.
2. Download `plumesign-windows-x86_64.exe` v2.7.3 from
   <https://github.com/claration/Impactor/releases/tag/v2.7.3> and save it here
   as `plumesign.exe`. SHA-256:
   `94664749fbbceb9a16bf89583f473dafb9b35c8d058a9d8665dc963b3453c6fc`.
   It is ignored by Git.
3. Run `.\install-ios.ps1 -Login` and enter the Apple ID. The password is
   visible while typing. The session and signing key are stored in
   `%USERPROFILE%\.rustopia-ios`; keep that folder private.

The GitHub download uses the repository owner's login already stored by Git.

## Use

```powershell
.\install-ios.ps1                        # wait for HEAD's build, then install
.\install-ios.ps1 -DispatchBranch main   # also start a build if HEAD has none
.\install-ios.ps1 -Latest                # newest successful build, any branch
.\install-ios.ps1 -Latest -DownloadOnly  # fetch without installing
```

Apps signed with a free Apple ID expire after seven days; installing again
renews them. The first install can revoke the Apple ID's existing signing
certificate, such as AltStore's. Reinstalling AltStore with the same Apple ID can
revoke this one in turn, so use separate Apple IDs to keep both.
