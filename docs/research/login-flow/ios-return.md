# iPhone browser sign-in investigation

On 2026-12-16 the Windows host inspected the App Store Growtopia 5.62
build 439 IPA (SHA-256
`e151c511220688987bdbb3531b2ed5c91baaabe3bcb65bb115bf3db1cf0cc582`).
The ZIP integrity check passed. Python zipfile, plistlib and struct supplied
the evidence. No decryption or Ghidra decompilation was performed.

## What the package establishes

- The main Info.plist registers only the grow scheme. The signed XML
  entitlements in LC_CODE_SIGNATURE slot 5 include Apple sign-in (Default)
  and omit associated domains. Neither identifies the Google completion path.
- The main arm64 executable has LC_ENCRYPTION_INFO_64 cryptid 1 over
  [16384, 41828352). This includes __text, __cstring and __objc_methname.
  Readable class references include SFSafariViewController, WKWebView and
  ASAuthorizationAppleIDProvider. SDK code can account for these references.
- Searching decompressed Payload files for literal ASCII and UTF-16LE
  grow://, login.growtopiagame.com, google/callback, apple/callback,
  onloginselection and ASWebAuthenticationSession found no matches.
  Encrypted or dynamically constructed strings remain unknown.
- The supplied image shows Safari controls. The user observed automatic
  dismissal after success. Neither observation reveals the return channel.

## Integration decision

Keep the Windows-only button gated until a supported iOS completion path
is established. The [Windows flow](google-login.md) consumes a response
body. [Safari's sheet](https://developer.apple.com/documentation/safariservices/sfsafariviewcontroller)
does not expose that body. A provider callback to the game's website and
a subsequent return to a native app are separate steps.

Confirm whether the service supports an app-specific return URL or a
documented session completion check for an independent client. Do not
register the official app's scheme. A cancellation test can identify UI
components but cannot establish successful delivery. Verify success,
cancellation and server-confirmed account state separately on a device.

A 110-second USB log check on the paired iPhone retained only fixed
event labels. Only the game name matched. No sign-in action was confirmed
during that window. This result cannot exclude any return mechanism.

## Diagnostic branch

On iOS, choose Live, Google / Apple, then a provider. The diagnostic uses
the desktop discovery and dashboard profile as a control. It starts an
ephemeral ASWebAuthenticationSession at the dashboard's validated provider
link. Safari does not inherit the dashboard HTTP client's cookies. A failure
may therefore indicate a session boundary or platform difference.

Close the provider sheet before entering credentials. Check the result
panel, then repeat with the other provider. The system watches only for the
personal.growtopia.rewrite scheme during this session. Nothing asks the
service to redirect there. No callback payload is consumed or recorded.
Check that cancelling dashboard loading cannot reopen the sheet, that
Custom mode hides the button, and that ordinary Grow ID remains separate.
The unsigned IPA keeps the iOS branch's original identifier. Reuse the
existing signing team and signing tool settings when installing an update.

## First device test and discovery fix

The first iPhone test reported "Server lookup unavailable" before browser
presentation. That build mapped multiple failures to one label. Windows
5.62 discovery returned HTTP 200 with a commented #maint notice, which
the diagnostic incorrectly treated as an outage. Only a nonempty maint
field should stop discovery. The browser no longer resolves the game
socket. The dashboard also intermittently returned a retry request with
HTTP 200. Retry only that explicit pre-selection response, with the same
delays as Windows and cancellation between attempts.

The Windows-hosted ios_browser_live_dashboard test subsequently resolved
both official links without opening them. This does not establish Safari
presentation or callback behavior on iPhone.
