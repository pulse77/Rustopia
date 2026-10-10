# Chat sending and commands

The existing Rust client now opens chat with Enter, the HUD chat bubble, or `/`
to begin a command. Enter submits and closes the editor; Escape closes it
while preserving the draft. Backspace removes the last Unicode character.
Movement and tile editing are suppressed while the editor is open.

## Windows provenance

Confirmed target: existing GrowtopiaReversal-v2.994 project, Growtopia.exe,
Windows x86-64, image base 140000000. Static decompilation of 1401dfbdc
reads the text draft, clears the input field, concatenates `action|input\n|text|`
(string 140352820; reference 1401dfe7f), and calls 14028503c with application
type 2 when connected. No command-specific branch was observed in this routine.
Raw decompilation is retained in [evidence](evidence/chat-send-windows.json);
the verified source mapping is also saved as a Ghidra bookmark.

`Session::send_chat` uses that envelope for ordinary text and intact slash
commands. Existing reliable channel-zero transport sends it during polling.
Both `OnConsoleMessage` callbacks and type-3 `action|log`/`msg` replies feed the
bounded 32-entry console history. Messages are displayed only on server replies.

The 256-byte limit, rejection of control characters and pipe delimiters, world
state gate, and blank-draft suppression are reconstruction/private-fixture
policies, not recovered native editor limits. The append/backspace editor,
input height and append/backspace editing remain reconstruction choices. The
editor is now docked inside the console footprint, with the handle below it,
matching the supplied comparison screenshot. The detached Send button was removed.
Clipboard, IME, caret navigation, selection, console wrapping/scrolling and
avatar speech bubbles remain pending. Unicode can be transmitted, but glyph
coverage depends on the original fonts. Server capabilities determine commands.

## Validation

2026-10-10 chat layout follow-up: 73 tests passed. Original-asset `chat.png`
was inspected with the draft `hello world`. Layout checks cover collapsed,
default and resized console heights, input/handle hit regions and camera edges.
Keyboard-event checks cover named Space, physical Space with character or
unidentified logical keys, exactly one insertion per event, key releases,
Control suppression and the existing byte limit. Input uses Bevy's produced
text when available, with a logical-character fallback. Context7 `/websites/rs_bevy`
and the installed Bevy 0.18.1 keyboard definitions corroborate the physical/logical
key distinction. These checks do not claim native-runtime UI or OS keyboard parity.

- Earlier `cargo test --locked`: 72 tests passed, including exact chat/command packet
  encoding, invalid input/state rejection, bounded text-log reception, HUD
  Send hit targets and suppression of world targeting during chat.
- Original-asset rendering inspected in `title-client/validation/hud-reference/chat.png`.
- `scripts/world-smoke.ps1 -InteractionProbe`: passed against an isolated copy
  of the supplied listener. Added checks sent `/help`, received its command list,
  sent `ChatProbe hello`, and observed the server broadcast in console history.
  Existing break/pickup/place checks also passed. Retained logs:
  `title-client/validation/world-d13e61cf919146cb954cac9581f7de39`.
- Debug and release builds are standalone. No original client was launched in
  this pass; private-fixture interoperability and static evidence do not prove
  original-runtime chat UI parity. Live keyboard/mouse editor behavior has not
  been independently automated in this pass.
