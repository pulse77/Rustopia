# Offline secondary title menus, Windows 2.994

These findings come from the authoritative Windows client in Ghidra project
`GrowtopiaReversal-v2.994`, with Android symbols used to identify shared routines.
Raw Windows decompilations are retained in `docs/evidence/title/aux-*.txt`.
They establish static control flow and text, not runtime visual comparison.

## About

`FUN_1401c9950` corresponds to Android `AboutMenuAddScrollContent` (`009e8750`).
It creates a scrolling About heading, version/copyright/creator text, link
buttons, a Credits heading, then credits text and screen resolution.

The text starts with the game name/version dynamically obtained from app
helpers, followed by:

```
(c) 2013 Ubisoft Entertainment. All Rights Reserved. Growtopia logo, Ubisoft and the Ubisoft logo are trademarks of Ubisoft Entertainment in the U.S. and/or other countries

Growtopia created by:

Seth A. Robinson - Has been designing and programming games for like, forever, man.
Mike Hommel - Another indie who's made like a million things.
```

Link button labels include Privacy Policy (the decompiler references a data
symbol for its label), Terms of Use, EULA, Growtopia Forums, Growtopia On Twitter,
and Growtopia On Facebook. Creator entries have `hommel`/Robinson link actions.
The raw dump retains exact inline backtick color codes and stacking calls.

Credits text is:

```
Original soundtrack by Cory Mollenhour (cory.mollenhour.com)
Additional music by Firebrand Boy (Philip Cunningham, firebrandboy.org)
No Frills Cumbia by Kevin MacLeod (incompetech.com)
Additional Music by DST (nosoapradio.us)
```

The engine credit is conditional on platform ID: 0 selects
`Audio engine: Audiere: A High-Level Sound Playback System Audiere (C) Chad Austin 2001-2003`;
2 selects `FMOD Sound System, copyright (C) Firelight Technologies Pty, Ltd., 1994-2014`;
1 selects `Audio engine: CocosDenshion - Copyright (c) 2010 Steve Oldmeadow`.
Windows default platform helper `FUN_14009fa48` returns 0; the cached-platform
getter at `FUN_140078ae0` has an imperfect inferred return signature. Thus
Audiere is the supported default Windows inference, rather than listing all
three engine credits together.

The remainder is:

```
Assorted icons by Lorc (game-icons.net)


Special thanks to:
Solange Hommel
Akiko Robinson
Phil Hassey (www.philhassey.com)
Mike Kasprzak (www.toonormal.com)
Mark Fassett (www.markfassett.com)
Cosmo Robinson and Shunta Ando

This product includes software from the Proton SDK developed by Seth A. Robinson ( www.rtsoft.com )

Screen resolution: <width> by <height>
```

Layout uses scaled x=5, y starts at scaled 50 (95 for the detected landscape
800/480 special case), text width from scaled 434 and height from scaled 200.
Each subsequent y derives from the previous entity's measured height plus
scaled padding (e.g. 20). Those virtual values require the parent renderer's
confirmed scaling helper; they are not physical pixels.

`FUN_1401cad1c` / Android `AboutMenuOnSelect` (`009e31e4`) implements Back with
a 500 ms slide/delete and return to MainMenu. External links first open a
Cancel/Launch confirmation popup. URLs include rtsoft.com, hamumu.com,
twitter.com/growtopiagame, facebook.com/growtopia,
growtopiagame.com/forums/, growtopiagame.com/support.php, and legal.ubi.com
privacy/terms/EULA. An email action offers support@growtopiagame.com. Offline
rendering can reproduce the menu and popup without fetching external content.

## Personal Settings

Windows `FUN_140219980` / Android `ParentalMenuAddScrollContent` (`00b23c14`)
builds Personal Settings, explanation, two masked password inputs, and checkboxes.
Explanation: `Set a password below and it will be required to access this menu.
Leave blank for no password.` Input labels are `Personal Settings Password:`
and `Password confirmation:`. Initial first password is the local `parentalpass`.
The confirmation has `inputLengthMax=18`, inputType/filtering/visualStyle set
through InputTextRender; visualStyle 1 is used for both inputs.

Windows `FUN_140218ebc` / Android `ParentalMenuOnSelect` (`00b22128`) implements
Back as discard (`Changes not saved`) and OK as validation/save. Unequal
passwords show `Your Personal Settings passwords don't match!` and retain the
panel. Equal passwords save `parentalpass`, update preferences, and report
`Changes saved. (no password active)` or `(password active)`. It returns to the
existing OptionsMenu, restores it after 100 ms and resets Options scrolling;
the child slides out over 500 ms. Verify panel text is built at
`FUN_14021c0b4` (Android `ParentalVerifyMenuAddScrollContent` `00b29bb4`); its
complete unlock flow was not analyzed in this pass.

| Checkbox label | Local storage |
|---|---|
| Filter inappropriate language | `swearFilter`, uint32 boolean |
| Disable public broadcast messages | `Client` mask 0x20 |
| Show chat only from friends | `Client` mask 0x1; first call's mask obscured in decompile, Android follow-up required |
| Disable adding friends | `Client` mask 0x2 |
| Disable guild invites | `Client` mask 0x40 |
| Disable guild flag | `Client` mask 0x80 |
| Disable player text on signs and bulletin boards | `Client` mask 0x4 |
| Disable Billboard | `Client` mask 0x100 |
| Disable In App Purchase options | `Client` mask 0x8; omitted when consent/account state equals 3 |

`FUN_1400a60e0` confirms the bit update helper reads/writes uint32 `Client` in
VariantDB, setting or clearing only the requested mask. OK also calls the app
save routine `FUN_1400a44fc`. If the app is connected, it additionally calls
`FUN_1401aaee4`; this conditional online notification is outside the offline
title scope. `Advanced Account Protection Enabled` is another conditional
label in the content builder; complete account protection behavior is unresolved.

## Privacy Settings

Windows Options content `FUN_140216720` creates `privacysettings` and `Parental`
buttons. The privacy settings content is `FUN_1402066d4`, distinct from the
older Android-named `PrivacyMenu` that offers legal policy links.

It explains collecting information for measurement, payments, debugging,
fraud prevention and supplementary services, then offers checkbox:
`I accept that Ubisoft processes my data for its own use\nor shares it with
trusted partners for marketing purposes.` Explanatory text says enabling it
provides more relevant information about games and ads based on activity and
preferences. Exact original text is in `aux-privacy.txt`.

Checkbox callback `FUN_1402073e0` reads `checked` and calls `FUN_1400a6998`.
The latter only writes app field +0x1380: checked => 1, unchecked => 2. It does
not itself make a network request or save to disk. Content treats initial state
-1, 0 or 1 as checked. Broader eventual persistence of this state was not traced.
This is sufficient to reproduce the offline checkbox behavior without invoking
Ubisoft services.

## Boundaries

No original executable was run by this worker. Pixel-perfect panel geometry,
scroll bounds, actual Windows platform cache value, password verification,
account-protection branches and external browser launch remain runtime/follow-up
questions. All original assets, saves and executable files were preserved.
