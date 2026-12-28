-- Type definitions for Growtopia: Rust scripts. The client rewrites this file at start.
-- For autocomplete in VS Code, add it to the Luau Language Server extension's
-- definition files.
--
-- Actions return true (or whether the client sent something) and otherwise nil or false
-- plus the reason.
-- Tile coordinates start at 0,0 in the top left corner.

type Tile = { x: number, y: number, fg: number, bg: number, flags: number, parent: number }
type Point = { x: number, y: number }
type World = { name: string, width: number, height: number }
type Player = {
	net_id: number, user_id: number?, name: string, country: string?, ["local"]: boolean,
	x: number, y: number, width: number, height: number, tile_x: number, tile_y: number,
	velocity_x: number, velocity_y: number, grounded: boolean, facing_left: boolean,
	dead: boolean, frozen: boolean, invisible: boolean, clothing: { number },
}
type LocalPlayer = Player & { gems: number, level: number? }
type Object = {
	uid: number, item: number, name: string?, amount: number,
	x: number, y: number, tile_x: number, tile_y: number,
}
type Stack = { item: number, name: string?, amount: number }
type Item = {
	id: number, name: string, rarity: number, action: number, collision: number,
	break_hits: number, grow_time: number, max_amount: number, clothing_type: number,
	ingredients: { number },
}
type Dialog = {
	name: string, texts: { string }, ok_text: string, cancel_text: string,
	buttons: { { name: string, text: string } },
	inputs: { { name: string, label: string, value: string, password: boolean } },
	checkboxes: { { name: string, label: string, checked: boolean } },
}
type Offer = { items: { { item: number, amount: number } }, locked: boolean, accepted: boolean }
type Trade = { partner: number, name: string, mine: Offer, theirs: Offer }
type Packet = { type: number?, subtype: number?, value: number?, x: number?, y: number?, tile_x: number?, tile_y: number?, reliable: boolean? }
type Waypoint = { name: string, tile_x: number, tile_y: number }
type FarmStatus = {
	area: { number }?, mode: string, status: string, crop: number?,
	harvested: number, broken: number, planted: number, collected: number,
}
type NetStatus = { connected: boolean, state: string? }

-- Pauses this task and returns the seconds that passed. Without a number it waits one frame.
declare function wait(seconds: number?): number
-- Loads scripts/<name>.luau once and returns what it returns.
declare function require(name: string): any

declare script: {
	log: (...any) -> (),
	error: (...any) -> (),
	wait: (seconds: number?) -> number,
	wait_for: (test: () -> any, timeout: number?) -> (any, string?),
	-- Runs a function beside the current one.
	spawn: (f: (...any) -> ...any, ...any) -> (),
	-- Calls f on an event and returns a function that stops it. Events and arguments:
	-- update(seconds), chat(line), callback(name, args, net_id), packet_in(info),
	-- packet_out(info), tile_changed(info), player_join(player), player_leave(info),
	-- dialog(dialog or nil), world_enter(name), world_leave(name), key(name)
	on: (event: string, f: (...any) -> ...any) -> (() -> ()),
	-- Values kept between runs, one file per script.
	storage: { get: (key: string, default: any?) -> any, set: (key: string, value: any) -> () },
}

declare player: {
	get: () -> (LocalPlayer?, string?),
	position: () -> (number?, number?),
	tile: () -> (number?, number?),
	is_dead: () -> boolean?,
	gems: () -> number?,
	level: () -> number?,
	-- Holds "left" or "right" for up to 10 seconds. Returns at once.
	move: (direction: string, seconds: number?, jump: boolean?) -> (boolean?, string?),
	jump: (seconds: number?) -> (boolean?, string?),
	stop: () -> (boolean?, string?),
	-- Finds a path to a tile and waits until it ends. true only at the tile itself.
	walk_to: (x: number, y: number) -> (boolean?, string?),
	-- With no_wait an instant flight does not wait a second to see if the server sends you back:
	-- true then only means that it was sent.
	fly_to: (x: number, y: number, no_wait: boolean?) -> (boolean?, string?),
	-- Flies to the drops in a tile, picks them up and flies back, all sent at once. true means
	-- that it was sent, with "returned", or "stayed" when there is no way back.
	grab: (x: number, y: number) -> (boolean?, string?),
	-- Joins the world again at the door in this tile, or at a new one there. true means that it
	-- started.
	hop: (x: number, y: number) -> (boolean?, string?),
	cancel_route: () -> (boolean?, string?),
	teleport: (x: number, y: number) -> (boolean?, string?),
	respawn: () -> (boolean?, string?),
	set_skin: (color: number) -> (boolean?, string?),
}

declare world: {
	info: () -> World?,
	-- Both wait until the client has arrived.
	join: (name: string, timeout: number?) -> (boolean?, string?),
	leave: (timeout: number?) -> (boolean?, string?),
	tile: (x: number, y: number) -> (Tile?, string?),
	-- A rectangle of tiles, or the whole world.
	tiles: (x1: number?, y1: number?, x2: number?, y2: number?) -> ({ Tile }?, string?),
	-- Tiles holding an item, by ID or part of its name.
	find: (item: number | string, limit: number?) -> ({ Point }?, string?),
	ready_trees: () -> ({ Point }?, string?),
	objects: () -> ({ Object }?, string?),
	can_edit: (x: number, y: number) -> (boolean?, string?),
	-- One use of the fist, wrench or an item. Leaves that item selected.
	punch: (x: number, y: number) -> (boolean?, string?),
	wrench: (x: number, y: number) -> (boolean?, string?),
	place: (x: number, y: number, item: number) -> (boolean?, string?),
	-- Uses the item that is already selected.
	use: (x: number, y: number) -> (boolean?, string?),
	-- Enters a door or triggers another tile.
	activate: (x: number, y: number) -> (boolean?, string?),
	-- Punches until the block (or an empty tile's background) is gone.
	break_block: (x: number, y: number, timeout: number?) -> (boolean?, string?),
	-- Picks up a dropped object the avatar touches.
	collect: (uid: number) -> (boolean?, string?),
}

declare players: {
	list: () -> ({ Player }?, string?),
	get: (who: number | string) -> (Player?, string?),
	wrench: (net_id: number) -> (boolean?, string?),
}

declare inventory: {
	items: () -> ({ Stack }?, string?),
	selected: () -> number?,
	count: (item: number) -> (number?, string?),
	-- Same as clicking the item, so a second select can use it.
	select: (item: number) -> (boolean?, string?),
	-- With a count, also answers the server's "how many" dialog.
	drop: (item: number, count: number?) -> (boolean?, string?),
	trash: (item: number, count: number?) -> (boolean?, string?),
	favourite: (item: number) -> (boolean?, string?),
}

declare chat: {
	send: (text: string) -> (boolean?, string?),
	history: (lines: number?) -> { string }?,
}

declare dialog: {
	current: () -> Dialog?,
	wait: (timeout: number?) -> (Dialog?, string?),
	set: (name: string, value: any) -> (boolean?, string?),
	check: (name: string, checked: boolean?) -> (boolean?, string?),
	click: (name: string) -> (boolean?, string?),
	submit: () -> (boolean?, string?),
	close: () -> (boolean?, string?),
}

declare trade: {
	state: () -> Trade?,
	start: (net_id: number) -> (boolean?, string?),
	offer: (item: number) -> (boolean?, string?),
	remove: (item: number) -> (boolean?, string?),
	accept: () -> (boolean?, string?),
	lock: () -> (boolean?, string?),
	cancel: () -> (boolean?, string?),
}

declare net: {
	status: () -> NetStatus,
	-- Sends a text packet such as "action|respawn\n". kind is 2 (default) or 3.
	send_text: (text: string, kind: number?) -> (boolean?, string?),
	-- Sends the bytes of a string as one packet.
	send_raw: (bytes: string, reliable: boolean?) -> (boolean?, string?),
	-- Sends a type 4 game packet.
	send_packet: (packet: Packet) -> (boolean?, string?),
	-- Handles a packet as if the server had sent it, for example 'call OnConsoleMessage "hi"'.
	inject: (text: string) -> (boolean?, string?),
}

declare mods: {
	-- Every toggle ("flags"), slider ("settings"), the farm and the recorder.
	get: () -> any,
	set: (name: string, on: boolean) -> (boolean?, string?),
	set_value: (name: string, value: number) -> (boolean?, string?),
	-- mode is "Break", "Place", "Plant" or "Cycle". Turn farming on with mods.set("AutoFarm", true).
	farm_area: (x1: number, y1: number, x2: number, y2: number, mode: string?) -> (boolean?, string?),
	-- The full cycle: harvest, collect, place, break, replant and wait, by itself. item is the
	-- block or its seed; without it the choice in the menu stays, else the selected item is
	-- used. keep_seeds are planted only when nothing is left growing.
	-- Turn it on with mods.set("AutoFarm", true).
	farm_cycle: (x1: number, y1: number, x2: number, y2: number, item: number?, keep_seeds: number?) -> (boolean?, string?),
	farm_status: () -> (FarmStatus?, string?),
	clear_farm: () -> (boolean?, string?),
	waypoints: () -> { Waypoint }?,
	add_waypoint: (name: string) -> (boolean?, string?),
	remove_waypoint: (name: string) -> (boolean?, string?),
	-- "record", "stop" or "play"
	recorder: (action: string) -> (boolean?, string?),
}

declare items: {
	get: (id: number) -> (Item?, string?),
	find: (name: string, limit: number?) -> ({ Item }?, string?),
}
