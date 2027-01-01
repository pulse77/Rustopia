# Punch types of the items with a class (5.63)

`own-types.tsv` lists each item whose class has a punch type of its own.

- `constructor`: the constructor was run from the 5.63 runtime dump in an emulator, and the type
  it left at +0x8 (`LoadAvroPunchType`, `1403fc350`) was read. `IsCorrectPunchType` compares the
  player's type with it. Of 736 classes, 658 constructors ran; 493 of them have type 0 and are
  not listed.
- `drawing`: the class has type 0, but its drawing code compares the player's type with this
  fixed number.

The live server's own table is not known: that it sends these types is an inference from the
client. `scripts/server/gen-punch-slots.py` makes the private server's table from this one and
from the installed item files.
