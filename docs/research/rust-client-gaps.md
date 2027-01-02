# Rust client gaps found by the server work

Things the Rust client doesn't handle yet, found while building the C++ server. Fix them in the
client; the server follows the real 5.63 client and doesn't work around them. Add a line when
you find one, and delete it when it is fixed.

## Decisions (2026-12-22)

- **Inventory and chat stay as they are.** Both follow the older 2.994-style interface on purpose,
  because the project owner prefers it. The 5.63 client has different interfaces for them (the
  inventory's favourites tab and search filter, for example). That is a known difference, not a bug:
  do not port them now. Moving to the newer ones may be looked at later. The newer chat also has channel
  tags and the server's time before each line (`GetChatSetting`, option `chatTimestamp`).
- **Future work, low priority:** the Seed Diary, card battles, pet battles, and items that very few
  players use. Everyday gameplay comes first. What already works of these stays in.
- **Skipped for now:** the mailbox, build grids and ad placement.
- **Partly done:** pets with their own drawing code; 21 are left ([parked-pets.md](parked-pets.md)).
- **Needs the original running next to ours:** about 170 `partial` rows of
  [coverage-status.tsv](coverage/coverage-status.tsv), mostly exact looks and timing.
- **Still to be decided:** whether to merge the iPhone touch branch, `codex/ios-playability`.
- **Chat bubbles and the console follow the original's text code** (`talk_bubble.rs`,
  `text_wrap.rs`), within the older design. Bubble rows are centred, chat has at most four rows of
  400 pixels, every second message is grey, and "Bubble Opacity" fades the box. Long console lines
  continue in the next row, and scrolling counts rows. Read in 5.43 with the bubble's numbers checked in
  5.63; not compared with the running original. Our own choices: the console wraps again when the
  window changes size, and an unclosed colour ends with its message. Server note: our server sends
  bubbles without "player_chat=", so the four-row limit does not apply there.

## Open gaps

The comparison of worn items with the running game stopped on 2027-01-02. What was done, what is left and
how to go on: [parity-handoff-2027-01-02.md](parity-handoff-2027-01-02.md).

- **Newer effects, ParticleV2** (`particle_v2/`, [parked-particle-v2.md](parked-particle-v2.md)): built
  on 2026-12-24 with a table of all 1,818 kinds, generated from 5.63. All kinds were drawn
  with the original's sheets in a test; 69 of them point at cells that are empty in the shipped game.
  The entries below say which items use them. All of it has unit tests only and was never compared
  with the running original, which 2.994 cannot show. Since 2027-01-01 three kinds throw an
  item's picture (0x7d, 0xde, 0xe0), a dash leaves copies of the avatar (0x1dd, 5.43 only), and 0xd2
  and 0xfe add their older particles. Particles fixed to the screen run in
  weathers. ChiggaLam's Hachimaki (14706) leaves rainbow copies of its wearer (`UseAvatarShadow`, 5.43 only).
- **Dungeons** ([dungeons-and-finders.md](dungeons-and-finders.md)): live dungeon worlds (terraform 25,
  server protocol 217 and up) with snapshots, prediction, monsters, punch, shots, panels and the party
  panel. Packet layouts, gates and physics constants were read in 5.63; collisions, hit stages and
  interpolation in 5.43 only. The start window, its challenges and its league table were read in
  5.63. Missing: a live check of that window, the arm aim of shots the server fires, particle systems
  of `NPCRenderers`. The older PvE rooms need protocol 999999 and never run. Our server has no
  dungeons (server note): unit tests only.
- **Finder items** (`finders.rs`): the Magic Magnet (8304) shows the item it follows on its icon. 5.63
  draws nothing else and sends nothing. The other finder items have no code of their own in the
  5.43 client, so the server probably decides what they do.

- **Login rules and captchas** (`login_prompts.rs`): the rules dialog, the typed captcha and the
  slider puzzle are shown, and only the player's own mouse can answer them; the control interface
  cannot. Never add code that works out an answer. Read in 5.63, unit tests only: our server was not
  seen to send them. Read in 5.43 only: the handle's grab margin, part of the layout, and Escape closing
  the puzzle. Missing: the web page captcha (`CaptchaWebViewListener`), and storing
  `user_accepted_rules` (no reader of it, nor a handler for `OnRulesAccepted`, was found in 5.63). The
  puzzle's pictures stay in memory; the original caches them. Our own addition: the puzzle shrinks
  when the original's size would leave the screen. The shape of the live pictures is unknown.
- **Shop:** `client/src/store.rs` draws the tabs, pictures, prices, header and purchase popup, and
  buys with gems, Growtokens or vouchers. The page was compared with two screenshots of the live
  5.63 shop at 1024x768; the popup was not. Missing:
  - real-money prices (the original asks its payment system, so they are not in the server's list);
    those items only offer their web page;
  - `store_details.rs` adds team icons, borders, `iconAlignment`, the back target and pages without
    tabs, read in 5.63. "Buy" on a page without tabs is drawn but does nothing. Disabled buttons are
    not greyed in the original (5.43 only). No captured page has a progress bar, custom button, label,
    animation or back target, so these were only tested with made-up pages;
  - dragging by touch: `store_motion.rs` scrolls with the mouse, and the client reads no touches;
  - the popup's darker shade (0.8) after an error message.
- **Auction block** (`auction.rs`, `auction_view.rs`): the setup and bid windows open when the
  server names them. Drawn with the client's own font, without scrolling or fading; the auction
  button of the event panel and the search page (`OnRequestAuctionPage`) are missing. What Start and
  Close send, the wait after a bid and the trade exclusion list were read in 5.43 only. Server note:
  our server has no auction blocks, so neither window was tried against a server.
- **Magplant** (`magplant.rs`): the remote's badge, first quick slot, planting sound and animation
  were read in 5.63. Server note: our server does not support item 5638 or its remote.
- **Trade window** (`network/trade.rs`, `trade_view.rs`, `trade_motion.rs`): read in 5.63. Missing:
  below protocol 195 Cancel and Accept sit elsewhere; the Check Prices text may not fade.
  Positions and text size come from screenshots.
- **Using a door** (`network/doors.rs`, `avatar_details.rs`): zoom, freeze and the "Entering world"
  message were read in 5.63; the message box's colour is 5.43 only. Our own addition: any answer, or
  4 s without one, lets the player go. The original waits for game packet 29 or
  `OnSetFreezeState(0)`. Server note: our `use_door` answers a door inside the same world with a bare
  `OnSetPos` or a chat line, which would leave the original frozen. A door closes an open dialog
  without an answer, and the tutorial keeps the main door shut (`access_zoom.rs`, read in 5.63).
  Missing: the second tutorial condition (feature 6). An open dialog stops every key, door keys
  included, in the original too (`OnArcadeInput`, `DialogIsOpened`, 5.43).
- **New players and help** (`guide_popups.rs`): the tutorial popup, the camera lock, the help window,
  the Community Hub and "Secure My Account" (it only asks the server; no account details are handled).
  The calls and records were read in 5.63; sizes, colours, the hub's field order, what its buttons
  send and how the camera uses the lock are 5.43 only, and the end of the hub's `dialog_return` is our
  guess. Server note: our server sends none of it and ignores `AccountSecurity`. Missing: tabs and
  special buttons on the hub's world lists, closing fades, scrolling long descriptions, and the other `FTUESet` calls.
- **Darkness** (`darkness.rs`): dark backgrounds, light tiles, torches and night vision were read in
  5.63 and seen in the Rust client only. In 5.43 only blocks, players, pets and the Phoenix Crown's fire
  light tiles; fire trails do not. Only read in 5.43: which
  pets glow, the reset when a block changes and the drawing order.
- **Checkout counter** (`checkout.rs`): its area and picture were read in 5.63. Server note: our server
  does not know item 9270, so only the Extractor Dynamo's outline was seen. No price or icon drawing
  for the counter was found in the original.
- **Running blocks** (`tile_machines.rs`): bubble and smoke machines were seen working in the Rust
  client; incense, the laser light's frames and the storm cloud's flicker and fade have unit tests
  only. Read in 5.43 only: the on-flag conditions, the incense chance and side range, and when a
  cloud's clock resets. The Laser Light's
  beam, Gavle Goat, Firewood Cradle, Green Fountain, Power Cube, Stage Fog, containment fields and
  others are in `tile_emitters.rs`; blocks described by XML files are in `tile_files.rs` (how they run
  is 5.43 only). Those have unit tests only. Server
  note: our server ignores the placing of a Storm Cloud (7202, item action 126) without a message.
- **Auction search and buttons** (`auction_page.rs`): the search page, the "Find Auction" button and
  the auction world's side panel. Checked in 5.63: the texts for search, start, close and bid, the
  30 s timeout, the 2 s between requests and the rest between bids. Read in 5.43 only: the sort
  numbers, the first sort and the first page (-1). Seen only as a picture drawn from made-up data:
  our server never sends `AuctionButton` or answers `auction_getpage` (server note). Our own choices:
  every opening starts a new search, a changed search starts again at page -1, and an empty reply ends
  the wait. Missing: the event panel's other buttons, the world lock plus button, touch scrolling
  and the on-screen keyboard. The buttons may overlap our older screen layout.
- **Title icons** (`title_icons.rs`): the picture beside a name, the legendary title's name colour and
  the title's own wrench, read in 5.63 with unit tests; the `texture|x|y` form is 5.43 only. The live
  5.59 capture has only titles without a picture. `BlendMode` adds light when
  it is `BLENDING_ADDITIVE`; the other modes draw the usual way. Left out on purpose: the special
  colours of names (rainbow, anniversary and the like).
- **Marks at a name** (`player_marks.rs`, 5.63 `140506950`, unit tests only): the light behind a player in
  the spotlight (state bit 20), and in a world with a Royal Lock the arrows to everybody off the screen
  for who has access. The arrow's cell was read in 5.43 only.
- **Server messages** (`server_messages.rs`): mission timer, boss health, storyline numbers, NPC
  lines and tutorial arrows were read in 5.63 and have unit tests only; our server sends none of
  them. Arrows also point at items, blocks, drops, wrenches and empty tiles (`small_gaps.rs`).
  Missing: surgery buttons as arrow targets, the "nothing nearby" messages.  Read in 5.43
  only or assumed: arrow target codes and picture, NPC fade order.
- **Items that act on others, and dances** (`clothing/area_items.rs`): Conquest's Helm, Howling Pineapple Crown,
  Royal Mean Machine, both marching batons, the instruments' dances, the maracas, loud items' waves,
  the Mirage Platform's sizes and the flag pole slide were read in 5.63. Read in 5.43 only: the music
  punch starting a dance, the slide's arms, the Funhouse Mirror, The Fattenator, the sizes set by state
  bits and how fast a size changes. Missing: the wave of the
  baton arm, a baton holder sliding on ice, and the slide's hidden arm. What an item does to a second
  player has unit tests only.
- **Deaths and what they leave behind** (`special_deaths.rs`): the angel, ghost, bats, flames and spirits,
  the gauntlets' and Radiant Doomstaff's deaths, the Phoenix Crown's return, and the double-jump sounds
  of 7582 and 7734. Until 2026-12-22 no death left anything. Missing: the
  gauntlet's feet easing back, the doomstaff's running sparks and the wing feathers. Read in 5.43
  only: that a jump or punch packet revives a dead player.
  Since 2027-01-01 the death ends by itself after 2.5 s while the freeze stays, a second death
  resets the punch and the race timer, a dead player keeps following its packets, and another
  player's death shows on the Demon Crystal or Naval Mine it touches (`OnKilled` 14050ee60,
  1403c3840). Bats, flames, bubbles and sparks keep coming for the first second, the Phoenix Crown's
  fire flies to the respawn point and lights dark tiles (`OnUpdate` 1403da160), and a bought return
  starts at the respawn tile 410 or the world's start (1403d9500). These have unit tests only.
  Every class that overrides `OnKilled`, `OnDeath` or `OnRespawned` was read in 5.43.
  Seen in the Rust client: the angel, phoenix, bats, gauntlet 6874, doomstaff, hoverboard 8834, spirit 9008.
- **Thrown and held items, after-images** (`thrown_items.rs`): the shots of punch types 82, 83 and 100,
  resting balls and yo-yos, carrying an egg, wing-beating arms (7350, 9742), Superstar Shades, Angelic
  Aura, UV Aura, Ring of Water. Our server uses none of the three punch types, so those have unit tests
  only. Missing: the glow of state bit 25, Radiant Doom Staff's two emitters and part of
  the hand items with their own class (`clothing/hand_emitters.rs`, `clothing/own_punches.rs`). Approximate: UV Aura's timing and the shaking coloured copies.
- **Clothes that change by themselves** (`clothing/look_changes.rs`): rainbow items, face items that hide on some
  expressions, motorcycle riders' legs, Neon Gum, Winterfest crowns and other server-given looks,
  flashing wings (12638, 14004, 14006), Galaxy Skin, Mage's Orb and pulsing items. Missing: Galaxy Skin's
  dust and outline, the pulses of 9356 and 11464, and the lifts of motorcycles 6376 and 8958. A light
  Pure Being's face is drawn over its hair and hat here, not under them. Seen in the Rust client, except the wing
  flash, the face items' hiding and the server-given looks (unit tests only).
- **Transformations and rides** (`clothing/transformations.rs`): the Growformer robot, Winter Bot set, Diamond
  Dust, Fox Spirit, Mystic Tonfas, Dragon Masks, pirate ship, cardboard box, Nightking's Capes and Snow
  Leopard Tail. The arm poses for cars, horses, boards, big guns and the like were recorded by running
  the 5.63 code. Read in 5.43 only: the robot's 900 ms change, most change sounds, the fox crystals'
  return, when the box shows, the ship's rear hull and lift, and which item wins when two set the arms.
  Puffs and trails of most changed clothes run through `clothing/emitters.rs`. The guests, street animals and spirits
  that replace the wearer are in `clothing/guests.rs` (frames and flags from 5.63; missing: the Beastformers'
  wings and trail). Missing: the Gatotkaca set. Assumed: horse 8356's idle pose. Server note: most changes need state bits our server was not
  checked for, so they have unit tests only.
- **Daily Reward and hidden menus** (`daily_reward.rs`): the reward screen, its countdown and what the
  claim and reset buttons send were read in 5.63, as was the tutorial mode of `OnHideMenusRequest`.
  `OnAchievementCompleted` shows nothing in 5.63. Read in 5.43 only: the countdown's font and which
  picture carries it. Missing: the inventory menu's button that asks for the screen, a banner that is
  also a link, the 0.2 s slide of the top panel and the tutorial's own button. The countdown's colour
  is a guess. Server note: our server sends none of these calls, so there are unit tests only.
- **Special blocks** (`tile_extras_view.rs`): the Haunted Portrait, Doppelganger Projector, Demon
  Crystal and Undersea Mine were seen in the Rust client; the trap walls, playing cards, hidden block,
  guild emblem, silkworm tile and Vampire Bed lid have unit tests only. Read in 5.43 only: the card
  sheet's name, the silkworm's fields and growth, when the emblem is drawn, the calendar caption.
  Server note: our server did not place a trap wall (6154) and gave no message.
- **Punch effects** (`punch_effects.rs`, `punch_particles.rs`): laser beams, the thrown rose, the
  spring fist and the blue flames were seen in the Rust client with a forced punch type. The emitters of the punch
  types are in `punch_emitters.rs` (5.63), those of items with their own class in `clothing/own_punches.rs`
  (mostly 5.43 only). Those that follow four masks and wings, and the Mystic Wolf's leap, are in
  `clothing/mask_punches.rs`. Missing: the avatar's size
  and mount where a shot starts at neither the hand nor the shoulder; the ball of type 173 does not follow the bat. The rose's two looks and type 173's tenth punch are
  random here, counted in the original. Read in 5.43 only: whose sound plays for types 200-235, the
  arm targets of most types and the firework's odds. Server note: our server knows the punch types
  of older items only, so most newer weapons throw the plain fist there.
- **Customisable items** (`clothing/custom.rs`): the Rift Cape and Wings, Infinity Crown, Aura and Fist,
  Equinox scarf, EQ Aura, Minokawa Wings, Seasons crown, dragon charm and banner bandolier follow the
  server's settings. Most drawing was recorded by running the 5.63 code. Read in 5.43 only: the cape's
  change frames after the first, the dragons' blending, the EQ Aura waking on a dance, seated places,
  and how the Infinity files name their parts. The Rift Cape's and Wings' emitters run. Missing: the
  Infinity Crown's rays, the Minokawa Wings' laser, muzzle and hit, and the Minokawa pet.
- **Looks set by the server** (`avatar_styles.rs`): role skins and icons, bought deaths, the two party
  hats, balloon and plasma styles, Pure Being, the pizza paddle and the billboard. On ordinary servers
  a bought death leaves the avatar standing still: 5.63 moves the body only when the server's protocol
  is above 999999, and draws the rest with the
  emitters of `special_deaths.rs`. Missing: Coming Home's last puff (0x19c, only above 999999). Not
  confirmed: which bought return is number 1 and which is 2. Read in 5.43 only: balloon style 3, the third
  bought death, Angel of Mercy's 600 ms and the paddle's cells. Server note: our server's
  source names none of these messages, so only the default styles were tried.
- **Weapon hit effects** (`weapon_feedback.rs`; hits were seen in the Rust client, block breaks have unit
  tests only): what certain weapons, eye shades, hats, shoes and
  pinatas throw off when a block is hit or broken was read in 5.63. Read in 5.43 only: the sound
  override's gate and the paintball marker's punch. Emitters are in `tile_hit_effects.rs`,
  `clothing/item_hits.rs` (items with their own class, 5.43 only) and `hit_marks.rs` (`OnHitVFX`). Missing:
  marks from an item's XML file, the doomstaff's bobbing, and the hits listed in `clothing/item_hits.rs`. The
  original's "no particles" option is not checked, and the petals' alignment is a guess.
- **Special name styles** (known, not planned; the user said documenting them is enough): the server
  can mark a player with `maxLevel`, `doctor`, `master`, `donor` or `euphoriaTitle` in the country
  text. Read by another session in 5.43 only (`NetAvatar::SetCountry` 140b8ba90 and the name
  drawing), not checked in 5.63: max level gives a light blue name with a coloured shadow and a slow
  size pulse, doctor a red name; the other three have styles of their own. A battle team colour wins
  over maxLevel, master and doctor. Our client stores the flags as `badges` but does not draw these
  name styles. From the user's memory, unconfirmed: the live max level is 125 and gives the blue
  name; the doctor title needs about 5,000 surgeries. Unknown: the real numbers, and whether the
  name also gets a prefix such as "Dr.".
- **Server note, level cap:** our server stops at level 100 (`session.hpp`, and the save check in
  `player_store.hpp`). The user would like it raised to the live maximum, once that is confirmed.
- **Server note, retired item numbers:** 1494 and 3308 are both named "ERROR!" in the v27 catalog.
  The 5.43 names call them `THINGAMABOB_OLD` and `DA_VINCI_WINGS_OLD`; the real items are 8284 and
  8286. Our server still uses the old numbers: Thingamabob in `surgery.hpp`, `salesman.hpp`,
  `legendary_quests.hpp` and `lab-recipes.hpp`, Da Vinci Wings in `lab-recipes.hpp` and
  `playmods.hpp`. Found by reading, not tested. The growtopiawiki.com pages blame a duplication
  glitch in January and February 2019.
- **Surgery** (`surgery.rs`): the operation is a server dialog that works. The Operating Table
  (14662) and Auto Surgeon Station (14666) have unit tests only. Missing: a table seen through a
  disguise, mirrored offsets on a flipped station, and the Vampire Bed (14870). Read in 5.43 only:
  the component's key names and the blanket's height. Server note: neither block is in our server.
- **Block captions** (`tile_info.rs`): texts, colours and fade times were read in 5.63; a tree, solar
  collector and giving tree were seen in the Rust client. There is no separate info popup, and no
  list or timer of active effects was found in the 5.63 strings or interface files. Since 2027-01-01
  the 5.63 dispatcher was followed branch by branch: locked and unnamed doors, mannequin texts, base
  names in vending captions, another player's billboard over a sign, and the two options that hide
  player texts and fade bubbles. Emoticon codes become
  pictures. These have unit tests only. Read in 5.43 only: the box's position and how a caption stays while you stand there.
- **Jammers** (`jammers.rs`): the hit sound, Antigravity Generator and Guardian Pineapple aura have
  unit tests only. Missing: with two jammers of
  one kind, removing either switches the original's off, ours keeps the other. Unknown: whether the
  aura shows in the avatar's shadow. The Signal, Zombie, Ghost Charm, Mini-Mod and Balloon jammers
  have no client effect that we found. Server note: nothing was found that sends the aura bit.
- **Special clothing** (`item_renderer.rs`, `clothing/render.rs`, `clothing/effects.rs`): items with
  a render file, the main wings, parasols, jetpacks and the Rayman set are drawn. Most items with
  a class of their own are not (the `code` rows of `coverage/clothing-classes.tsv`); see
  [clothing.md](clothing.md) for the list. `clothing/classes.rs` draws 309 of them and
  `clothing/hands.rs` 143 hand items; `clothing/particles.rs` gives about 120 items their particles.
  Not compared with the running original.
- **Furniture poses** (`furniture.rs`): sitting, sleeping in a bed and the robot, pineapple and
  kangaroo figures were seen or tested in the Rust client only. `seat_details.rs` adds the Hiding
  Horse (16438), the running Burrito Bronco, the turned Dining Table (10254), the rotten pineapple
  and the kangaroo's alternating hands, read in 5.63. Read in 5.43 only: that the rotten body is
  `pbodrot.rttex`, the kangaroo's frames, leg colour and facing. The
  kangaroo punch's particles are in `clothing/punches.rs`. Missing: a burrito whose rider
  vanishes keeps running. The rotten pineapple and the burrito have unit tests only. Server note: our
  server refuses to place the burrito (9614, "item requires special gameplay") without a message.
- **Whole-body effects** (`body_effects.rs`): the enchanted robe, dumb rock and present goblin figures,
  force shield, guardian pineapple, orbiting ghosts, star fighter shoes, winged shoes, thruster boot
  sparks, the airlock death and the Dance Master were read in 5.63. Read in 5.43 only: that tile 6398
  starts the airlock death, and the dance music's file. The pineapples of the
  pineapple holiday orbit (`active_holiday`, 5.63 GameLogic +0x3bc). Missing: the face alone when "no body" is set on such a figure, Diamond Dust's mannequin and the static
  beach ball. Our own reading: each dance item uses its own reach; 5.43
  swaps one. Seen in the Rust client: both goblins, a circling ghost, the folded star fighter, the
  Riding Firefly and the thruster boots; the rest has unit tests only. The Sprite's Robe was only worn
  under a goblin mask, so its figure was not seen. Server note: the airlock (6398) could not be placed
  in our test, and nothing was found in our server that sets the state bits for the robe, shield,
  guardian or rock.
- **Disguises** (`disguise.rs`): no particles, and an avatar cannot sit on a disguised tile. Server
  note: our server never sends a disguise, so this was only tested with fixtures.
- **Battle on spawn (server note):** 5.63 `OnSpawn` (14055f5c0) reads `battle|`, `bflag|` and
  `bscore|`, and the client now does too, but `spawn_record` in `server/src/session.hpp` never sends
  them, so a player who joins mid-battle sees no teams there.
- **Pet Trainer (server note):** the server sends tile 3554 without its extra data, which 5.63
  `Tile::Set` (`0x14069c340`) makes the client read, so a trainer battle cannot be tested live.
  Same fault as the Game Generator below.
- **Pet battle challenge (server note):** `number()` in `server/src/pet_battles.hpp` does not
  accept the trailing `|` that dialog replies carry in `embed_data` fields (`netID|N|`), so the
  wrench dialog's challenge button does nothing.
- **Game Generator:** battles (game updates 27 and 28) have only offline tests. The live test
  `a_game_generator_battle_runs` is written but not in `server/integration.py`: the server cannot
  place a working generator. `/unsafeedit` (`place` in `server/src/smod_tools.hpp`) sends item 1660
  without its tile data (kind 0x11), which 5.63 expects for that item, so the client drops the
  world. Missing: the icon of
  avatar flag bits 21/22 outside a battle. The flicker of the staging platform and goal icons is a stand-in. Not compared with the running original.
- **Pets:** worn pets are drawn and move (`pets.rs`). Still missing:
  - 21 pets with a render object of their own and Shadow-You (16384) are not drawn; the ids are in
    [parked-pets.md](parked-pets.md). The rules of the 40 that are drawn are mostly 5.43 only;
  - clouds of the Food Replicator (12850) and the punch effects of the Avocado Advocate (13426);
  - the shadow pet's trail (particle 0x7f): it is tracked (`Particles::shadows`), but `pets.rs`
    has no draw call for it;
  - movement per class comes from the 5.43 bodies. In 5.63 only `Update`'s own logic and
    `RenderAPet`'s constants were compared; nothing was compared with the running original.
- **Weapon punches:** `weapon_punch.rs` plays the sounds, shots, flames and arm poses.
  `clothing/punch_types.rs` holds the clothes and transformations that change the type (5.63), and
  `clothing/punch_poses.rs` the arms of the items with a class of their own (types 236 to 248; read in
  5.43, compared with 5.63). A class without a pose stretches the fist. These newer parts have unit
  tests only. Still missing:
  - the pet's boxing arm for pet punch (7) in the world;
  - a hand pet worn beside the Blood Dragon or a Mystic Wolf should give the punch to that pet;
  - the arm of the Astral Crest (14146, 14148) and the changing face of 13188;
  - the pose of a wearer of face item 4288, which 5.63 takes from punch type 27;
  - avatar scale is used for the shoulder only, not for eyes and heads;
  - outside flames, the pet attacks briefly at the start for some punch types and not at all for
    others, where 5.43 keeps it attacking for the first 0.2 s;
  - the `OnPunchStart` constants were read from 5.43 and matched to the 5.63 case table by strings
    and particle numbers, not compared float by float;
  - not compared with the running original.
- **Pet battles** ([pet-battles.md](pet-battles.md)): drawn and playable. Still missing:
  - the Discoball Companion (15278) is not drawn: its item names no sheet, and 5.43 does not use
    ItemRenderers files in battles. The six others with such a file show their item's sheet, by the
    same 5.43 rule; not checked in 5.63;
  - `PowerParticleV2` is passed on; 5.63 itself never uses `HitParticleV2`;
  - the original keeps avatar pointers, here a battle ends when its player leaves;
  - not compared with the running original.
- **Looking for an item** (`find_arrow.rs`): game packet 37 points an arrow at the nearest tile or dropped
  item for 30 s, and pings it with the Geiger Counter's particle (0x72) once it is on the screen. Read in
  5.63 (`140458e70`, `1408424af`), the ping's drawing in 5.43 only; unit tests only. Missing: the
  tutorial's use of the same arrow (`HudIndicatorObject`), and disguised tiles as a target.
- **Adventure items:** game update 35 is handled, but has only offline tests. Not compared with the running original.
- **Carnival:** `OnCountdownStart`/`OnCountdownEnd` are stored on the avatar
  (`network/session/avatar_calls.rs`) and the clock and score are drawn; not compared with the running original.
- **Steam machines:** the moving frames of spikes 3772, revolver 3496, launcher 3498 and engine
  3558 are drawn (`steam.rs` `frames`; 5.63 `14046363d`, `140463770`, `140463934`, `140463d03`).
  Items 3262 and 3264 slide out of their block (numbers 5.43, item checks seen in 5.63). Not compared
  with the running original.
- **Entrances** (`access_zoom.rs`): Friends, Guild (with its role settings) and Team Entrances follow
  5.63 for the local player, with unit tests. Other players are tested by user ID only. Where the team
  sits in the Team Entrance's record is 5.43 only. Server note: our server has no guilds and never sends
  `OnSetFriendOfWorldOwner`.
- **Remembered zoom** (`access_zoom.rs`): a zoom set by hand is saved as `zoomSave` and comes back on
  entering a world and after doors when "Remember Zoom Through Doors" is on, never below half the best
  zoom. A zoom by hand has no ease in 5.63 (`ModZoom` 14057d7f0). F3 and F4 zoom while held, as in
  `LevelTouchComponent::OnUpdate` 14057f940. On purpose the client zooms out further than the original,
  whose limit is half the best zoom. Pinching is in the iPhone branch only.
- **Forced colours and wall hanging** (`state_looks.rs`): grey (state bit 12 or hair 1216), green (bit
  16), and the hanging pose with its sound, read in 5.63. Missing: tints of render objects and the eyes.
- **Emoticons** (`emoticons.rs`): codes such as `(wl)` become the font's pictures in chat, bubbles,
  broadcasts, figures' lines and `add_smalltext_forced`. The codes come only from the server's
  `OnEmoticonDataChanged`, whose format is known from a live 5.59 capture; the replacing rules are from
  5.43. Server note: our server never sends the list, so codes stay text there. An input field shows the
  pictures its player may use (5.43 only).
- **Swear filter** (`swear_filter.rs`, unit tests only): follows the setting for the console, talk
  bubbles, Super Duper Broadcasts and texts on blocks; sent chat is checked whatever the setting says.
  Whole words come from the installed `GameData/Localization/file.db`, patterns from the download
  `Profanity_Filter_Update.dat`. Without that download the original uses a list inside the program,
  which is not in this repository: put it, in upper case and one per line, in `swear_words.txt` in the
  client's own folder. Texts typed into one-line dialog fields are covered and marked before they are
  sent (5.63 `14074a77e`); passwords are left alone here on purpose. Missing: the counts sent to the publisher (left out on purpose).
- **Small things** (`small_gaps.rs`, unit tests only, since our server sends none of it): items flying to
  a part of the screen, bedrock patterns on a new Kraken's Block, glue blobs, the Flaming Pepper haze,
  the diamond figure on mannequins, the hidden Exit World row and the tutorial's inventory height. The
  flights know three screen parts by name; the gem counter's name was not found.
- **Super Duper Broadcast:** shown in the console and as a dialog with a visit button.
  Server note: 5.63 (14055c8e0) reads the visit flag from the
  second value, but `sdb_send` in `server/src/late_features.hpp` sends an empty string there and the
  flag third, so on our server the visit button never shows.
- **Ancestral slot** (`clothing/ancestral.rs`): the artifacts' new looks for Winter Robe, Techno Visor,
  Adventurer's Whip, Monocle and Soul Orb, their circling stones, the whip's vine and the Ancient
  Shards are drawn. Unit tests only: our server sends no artifact. Future work, rarely worn:
  7256, 12344, 12346, 12380, 12388, 12390 and 13104.
- **Effects of worn items** (`item_particles.rs`, `clothing/emitters.rs`): the particle systems of every
  `ItemRenderers` file (read in 5.63) and the emitters and punches of about
  240 items with their own class. The header of `clothing/emitters.rs` lists which were compared with
  5.63; the callbacks (`clothing/emitter_callbacks.rs`) and the rest are 5.43 only. To compare the rest, the class
  methods (vtable+0x180) must first be defined in Ghidra, a few at a time. The punches of 11720,
  11882/84, 13116 and 13968 are in `clothing/mask_punches.rs` (unit tests only; the last mostly 5.43 only).
  Missing: the drawing of the wolf's leap (`pets.rs` has to add `clothing_punches.wolf.offset`) and
  the glowing ball of 11882/84 on an empty tile; emitters of 11140 (0x370, 0x372), 11300, 12640, 11724, 10178
  and 10054; the elemental glows of `charFlagsMay2019` bits 13-17, Galaxy Skin dust, the Gatotkaca
  set, and the classes the client does not draw.
- **Lightning weapons, Legendbot, Cape of Shadows and two-coloured item pictures**
  (`lightning_punch.rs`, `small_details.rs`): read in 5.63, mostly unit tests only. Our server
  sends no punch types, so the lightning was not seen in play. The shadow copies of state
  bit 18 and of item 8488 are in `state_particles.rs`. Icons of the interface take the rainbow and
  the skin colour, and steam machines their tubes. Missing on icons: the country on a Country Flag and the
  item a Magic Magnet looks for.
- **Machines and display tiles:** mannequins (all special bodies and stands), portraits, crystal
  colours and the Chi Harmonizer frame, fish mounts, Forge glow, Display Block items, item
  suckers, auto-action blocks, the Art Canvas, fish tanks and Fishgotchi are drawn
  (`tile_figures.rs`, `tile_contents.rs`, `fish_tank.rs`). Still missing or uncertain:
  - the XML particles of mannequins 15498 and 15820 (the sparkles of 13000 are in `tile_emitters.rs`), the
    clothing height offset (`GetClotingAvatarOffset`) and the neck flag of item 0x28ac; the two
    XML mannequins are hard-coded, not read from their XML files;
  - in portraits accoutrements, character flags, the text for hat 12958 and haunted portrait eyes;
  - most of `DrawObject`'s per-item special cases; its 10 degree tilt and 0.7 opacity are from
    5.43 only;
  - from 5.43 only, unverified in 5.63: the 32x16 severed head cell, the shiny bare-foot cell and
    the two shoes that ignore `NO_FEET`;
  - also from 5.43 only: the fish tank update rules (when a tank resets, the level effect) and
    the Fishgotchi field order. Tile changes are noticed by a 0.1 s scan;
  - a Battle Pet Cage (3548) shows its first pet: the picture that `BattlePets.xml` names, or else
    the item (5.43 only);
  - no heat label is drawn (none was found in 5.43 `DrawTile` either);
  - not compared with the running original.
- **Balloon Warz** (`balloon_warz.rs`): the hit colour, drips, the splash of game update 36 with
  its sound, the shield bubble and the name badge with bounty are drawn. The live test
  `a_war_balloon_colours_its_target` covers the hit on our server. Still missing or unsure:
  - the wheel tint of vehicle shoes;
  - from 5.43 only: the faction door frames of items 0x12e2, 0x12e4 and 0x12e6 and the faction
    rule of collision type 10, which the client treats like a VIP door;
  - from 5.43 only: front sleeve combining, the second hair frame staying untinted and exact
    particle movement;
  - badge offsets for some names;
  - not compared with the running original.

  Server: `effect_v2` in `server/src/faction_warz.hpp` writes the splash kind only to byte 7 of
  the message (+3 of the header), but 5.63 (`140567e54`) reads it from +4, so splashes never
  show on our server. `particle_v2` in `server/src/item_effects.hpp` already sets both.
- **Card battles** (`card_battle/`): game packet 42, `OnCardBattleDialogRequest` with its 20 s
  clock, the health bars, the music and the refused card drop are in. Missing:
  - every effect picture (`AddEmitter` kinds 0x161-0x170 need the emitter system);
  - which side the players face;
  - ignoring inventory touches and drags during a battle (`140577915`, `140577fd2`).

  Our server sends neither message, so only unit tests cover it. Not compared with the running
  original.
- **World details** (`world_details.rs`): the clocks' hands (server time from `OnSetBux`), the fishing
  line, sitting and sleeping avatars behind the others, the tile selected by game packet 38, the
  supporter's wrench, and Rayman's Fist charged with the punch key. Read in 5.43 only: the back layer
  before the middle one, the supporter's wrench, where clocks and the selected tile come in the drawing
  order, and the 30 s with its extension. Missing:
  5.43 may send two punches when the charge ends (we send one); a mouse release also ends
  a charge of the punch key. The comets of weathers 16 and 17 follow the same clock (5.43). Our server never
  sends packet 38 (server note), so only a unit test covers it.
- **Gem counter and slow connection** (`net_health.rs`): read in 5.63. The client counts gems it picks up
  itself and the number runs up with a sound; a later `OnSetBux` sets it. After 500 ms without an answer
  to a punch or a respawn the network icon blinks, after 30 s the client reconnects. The pearls have a
  row under the gems when the server asks for it; its place is ours, as this corner keeps the older
  layout. Missing: the captcha that the timeout closes. The icon and the timeout have unit tests only.
- **Dialog groups and settings** (`dialog_choices.rs`): checkbox groups that keep one box, and the two
  texts sent after OK in Personal Settings (`setFilter`, `setOnlyFriendsChat`), read in 5.63. Missing:
  the menus behind `setchatFilter` and `setGDPR`, and a swear filter box. Our server has none of these
  dialogs (server note), so they were only tested with made-up ones. Not certain: two worn items that
  use the same group number.
- **World Lock Bank** (`world_lock_storage.rs`): its windows and texts were read in 5.63 and its layout
  files. Read in 5.43 only: the first page (-1) and the case-sensitive world check of "Go To World".
  Our server has no bank (server note): it was tested with made-up replies only, never with real
  locks. Missing: the lock icon of the auction panel, which opens it too.
- **NPCs** ([npcs.md](npcs.md)): game update 34 is drawn and punches are sent, including the
  turkey boss, its feathers, the beach enemy and NPCs described by files (type 21, never seen in a
  capture). The server decides every catch and feather hit. Still missing:
  - every kind of event 5 is handled (`npc_effects.rs`), but the puke's mouth position, the sick
    and shaking face, the popcorn bag and the end of the popcorn animation come from 5.43 only;
  - the particle systems in the files of type 21;
  - not compared with the running original: exact look and timing.
  PvE NPCs (game update 41) are not a gap: the manager's entry points do nothing below server
  protocol 999999 (check `140445340`), its per-frame update has no direct caller, and the
  installed 5.63 catalog has no item with action 133. The client only hides such tiles
  (`pve.rs`).
- **Particles** ([particles.md](particles.md)): all numbered types run. Left:
  - 0x84 and 0x94 follow the body's lift (`m_adjustedPartOffset`), but not its place on a chair.

  Not compared with the running original: exact look and timing.
- **Item flights:** game update 19 mode 7 (an item flying to a named screen element) is ignored.
- **Player hits:** the client sends game update 23 when another player's punch hits it
  (`network/session/avatar_updates.rs` `remote_punch`), not for thrown items. 5.63 ignores update 23 from the
  server too (its switch at 0x1405683f0 has no case for it). Whether biting and the mod fights now start is untested.
- **Payment calls and login settings** (from reading the client source): `OnSendIAPConfirmation`
  and `OnDisableRemoveIAPScreen` are only stored. The supporter value of `OnSetBux` renames
  TRASH to RECYCLE (5.63 `14055eaa0`); the super supporter's is not read.
- **Instruments:** the note particles of `OnParticleEffect` (0x4a-0x4c, 0xe0) are drawn. Their
  fourth value shifts the pitch (`14046f8c0`). Not compared with the running original.
