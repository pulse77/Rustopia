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

## Second device test and supported return options

On build d02335b the user reported that after Google sign-in iOS offered
to open Growtopia. Accepting opened the original app. With that app removed
the handoff failed. The supplied screen showed the diagnostic started the
browser and ended with cancellation and no matching callback. This is
consistent with the original app's registered scheme, but neither the exact
URL nor its payload was observed. No screenshot or account data is retained.

The [Windows observations](google-login.md) identify a provider-to-website
callback. They do not describe the later website-to-iPhone handoff.
The saved-session check requires an existing refresh token. It cannot
establish the first session from just a browser dismissal. The native
Google callback reference in Windows does not prove iOS invokes it.

The [official login guide](https://ubisoft-mobile.helpshift.com/hc/en/26-growtopia/faq/2187-how-do-i-log-in-to-growtopia-google-apple-id-or-grow-id/)
covers the game UI. The public material reviewed did not identify
third-party callback registration, an independent client completion API,
or whether the app receives a code or a notification. Ask
[Growtopia support](https://www.ubisoft.com/en-gb/help/connectivity-and-performance/article/support-for-growtopia/000098124)
whether independent clients can register a return URL or use a documented
session exchange. Do not treat a browser close as proof of login.

The diagnostic requests an ephemeral browser session. Allowing shared
cookies may reduce repeated account entry but cannot change the return
destination. Keep isolation for the diagnostic until a supported handoff
is available.

## Third diagnostic: catch the existing return address

This build supersedes the callback settings described above. The session now
asks for the grow scheme, because it is the only scheme the original app
registers and that app opened after sign-in. This is still an inference until
a device catches the address.

- The scheme is session-scoped and is not added to Info.plist. Links opened
  outside the sheet should still reach the original app. Delivery while that
  app is installed needs a device check.
- The session shares Safari cookies so the provider can remember the account.
- The result panel lists field names and value lengths. It never shows or logs
  values. Unnamed text is only counted, because it may be the token itself.
- No token is kept and no game session is created.

Open questions for the device test: whether the callback is caught, whether it
carries a token, a code or only a notification, and whether the Windows
dashboard profile affects it. The same profile ended in a JSON page on
Windows, so browser detection by the server is a hypothesis.

## Third device result and the token exchange

On build da44daa the user completed Google sign-in and the session caught a
grow address: a 9 character host, then google, a 6 character segment and
callback, with the fields info (1448 characters) and token (1168 characters).
Only names and lengths were recorded. The host and the 6 character segment
are probably growtopia and native; neither was read.

Windows has a matching route. "Send native token." (5.59 `0x14107D2D0`)
percent-encodes two values and requests
`google/native/callback?code={}&token={}` on the login host, then shows the
loading state of the ordinary login page. Both strings are also in the decoded
5.62 snapshot at RVA 0x1DCD6F8 and 0x1DCD710. No info field was found in the
5.62 or 5.59 Windows images. Android 5.59 registers grow and forwards the
whole address to native code, which was not analyzed.

The live route accepts POST and answers GET with HTTP 405. With synthetic
values, both info and code end in a failed result. That does not show which
name is right.

The iPhone client now signs in with `client/src/network/auth/ios_login.rs`:

- One HTTP session requests the dashboard and offers its Google and Apple links.
  The first version posted the returned values to `/<provider>/native/callback`.
  That was wrong; see the next section.
- The reply uses the same parser as the Windows window. A token continues as
  the Windows `ltoken` login to the server from the same discovery response.
- The address, its values and the reply are never shown or logged. Errors use
  fixed reasons.
- The token stays in memory. Each app start needs a new sign-in.

Not verified: a real exchange, whether the values allow a second attempt, the
Apple return address, and game admission with an iPhone token. An account
without a linked Growtopia account is told to link it in the original game.

Reproduce the synthetic check with
`cargo test live_route_refuses -- --ignored`. Closely spaced runs get the
dashboard's retry reply.

## Correction: the official client opens the address as a page

On build eca02af the live service refused both native/callback requests with
real values. The native route belongs to the Google SDK sign-in, whose code is
an ID token. It is unrelated to the browser return.

Android 5.59 shows the browser return
([disassembly](../../evidence/login-flow/android-5.59-deeplink.txt)):

1. `Main.HandleDeeplink` passes the address without its scheme to
   `NativeAppInterface.OnDeepLinkProcess`.
2. `ConnectionScreenController` handles it as `OnGetDeeplinkData` (0x1B71C98)
   while its state field is 1. It prefixes `https:` and parses the address.
3. It builds `https://`, the discovered login host, `/` and the parsed path
   with its query.
4. It opens that address with the web view's plain load call, not the separate
   POST call. The ordinary page reader then takes the result JSON.

The client now does the same for a `/<google|apple>/<word>/callback` address,
keeping the path and query unchanged and using only the login host. The 6
character segment is probably mobile: with synthetic values, GET
`/google/mobile/callback` answers HTTP 500, while GET on the native route
answers 405. The client does not depend on that word.

This is Android 5.59 evidence. The iOS 5.62 executable is encrypted, so its
handling is inferred.

## Verified on iPhone, 2026-12-17

On build 3c5a8c4 the user reported a successful Google login on the iPhone.
This confirms the address handling above for Google. No log or screenshot was
kept, and joining a world was not reported separately. Apple sign-in, accounts
without a linked Growtopia account, and reconnecting remain untested.
