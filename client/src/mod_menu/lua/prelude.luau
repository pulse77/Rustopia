-- The script API: thin wrappers over the client's shared commands (commands.rs).
-- `bridge.call` runs one command and returns `reply` or `nil, reason`.
-- Every function here is described in growtopia.d.luau.
local bridge = ...

local FIST, WRENCH = 18, 32

local function call(cmd, args)
	args = args or {}
	args.cmd = cmd
	return bridge.call(args)
end

-- true, or nil and the reason.
local function act(cmd, args)
	local reply, reason = call(cmd, args)
	if not reply then
		return nil, reason
	end
	return true
end

-- Whether the client sent the action, or nil and the reason. false means it was not
-- possible yet, for example because of the punch delay.
local function send(cmd, args)
	local reply, reason = call(cmd, args)
	if not reply then
		return nil, reason
	end
	return reply.sent
end

local function read(cmd, field, args)
	local reply, reason = call(cmd, args)
	if not reply then
		return nil, reason
	end
	return reply[field]
end

function wait(seconds)
	return coroutine.yield(seconds or 0)
end

-- Waits until `test` returns something true, or gives up after `timeout` seconds.
local function wait_for(test, timeout)
	local deadline = os.clock() + timeout
	while true do
		local result = test()
		if result then
			return result
		end
		if os.clock() > deadline then
			return nil, "timed out"
		end
		wait(0.05)
	end
end

local function line(...)
	local parts = table.pack(...)
	for i = 1, parts.n do
		parts[i] = tostring(parts[i])
	end
	return table.concat(parts, " ", 1, parts.n)
end

function print(...)
	bridge.log(line(...))
end

script = {
	log = print,
	error = function(...)
		bridge.log(line(...), true)
	end,
	wait = wait,
	wait_for = function(test, timeout)
		return wait_for(test, timeout or 10)
	end,
	spawn = function(f, ...)
		bridge.spawn(f, ...)
	end,
	on = function(event, f)
		local id = bridge.on(event, f)
		return function()
			bridge.off(id)
		end
	end,
	storage = table.freeze({
		get = function(key, default)
			local value = bridge.storage_get(key)
			if value == nil then
				return default
			end
			return value
		end,
		set = function(key, value)
			bridge.storage_set(key, value)
		end,
	}),
}

local modules, loading = {}, {}
function require(name)
	if modules[name] ~= nil then
		return modules[name]
	end
	if loading[name] then
		error("module " .. name .. " requires itself", 2)
	end
	local chunk = bridge.load(name)
	loading[name] = true
	local ok, result = pcall(chunk)
	loading[name] = nil
	if not ok then
		error(result, 0)
	end
	if result == nil then
		result = true
	end
	modules[name] = result
	return result
end

local function route(x, y, mode, no_wait)
	local started, reason = call("route_start", { x = x, y = y, mode = mode, no_wait = no_wait == true })
	if not started then
		return nil, reason
	end
	while true do
		wait()
		local now = call("route_status")
		if now.id ~= started.id then
			return false, "replaced by another route"
		end
		if not now.active then
			if now.result == "arrived" then
				return true
			end
			return false, now.result
		end
		if not call("net_status").connected then
			return false, "not connected"
		end
	end
end

player = {
	get = function()
		return call("player")
	end,
	position = function()
		local p, reason = call("player")
		if not p then
			return nil, reason
		end
		return p.x, p.y
	end,
	tile = function()
		local p, reason = call("player")
		if not p then
			return nil, reason
		end
		return p.tile_x, p.tile_y
	end,
	is_dead = function()
		return read("player", "dead")
	end,
	gems = function()
		return read("player", "gems")
	end,
	level = function()
		return read("player", "level")
	end,
	move = function(direction, seconds, jump)
		return act("move", { direction = direction, seconds = seconds, jump = jump })
	end,
	jump = function(seconds)
		return act("jump", { seconds = seconds })
	end,
	stop = function()
		return act("stop")
	end,
	walk_to = function(x, y)
		return route(x, y, "walk")
	end,
	fly_to = function(x, y, no_wait)
		return route(x, y, "fly", no_wait)
	end,
	grab = function(x, y)
		local reply, reason = call("grab", { x = x, y = y })
		if not reply then
			return nil, reason
		end
		return true, if reply.returned then "returned" else "stayed"
	end,
	hop = function(x, y)
		return act("hop", { x = x, y = y })
	end,
	cancel_route = function()
		return act("route_cancel")
	end,
	teleport = function(x, y)
		return act("teleport", { x = x, y = y })
	end,
	respawn = function()
		return act("hud", { action = "respawn" })
	end,
	set_skin = function(color)
		return act("set_skin", { color = color })
	end,
}

local function tile_at(x, y)
	local tiles, reason = read("tiles", "tiles", { x1 = x, y1 = y, x2 = x, y2 = y })
	if not tiles then
		return nil, reason
	end
	return tiles[1]
end

local function use(x, y, item)
	return send("use_tile", { x = x, y = y, item = item })
end

local function current_world()
	local status = call("status")
	if status.page == "World" and status.world then
		return status.world, status
	end
	return nil, status
end

world = {
	info = function()
		local info = current_world()
		return info
	end,
	join = function(name, timeout)
		local wanted = string.upper(name)
		local inside = current_world()
		if inside and inside.name == wanted then
			return true
		end
		local ok, reason
		if inside then
			ok, reason = send("chat", { text = "/go " .. wanted })
		else
			ok, reason = act("join", { world = wanted })
		end
		if not ok then
			return nil, reason
		end
		return wait_for(function()
			local info, status = current_world()
			return info and info.name == wanted and status.player ~= nil
		end, timeout or 30)
	end,
	leave = function(timeout)
		local ok, reason = act("leave")
		if not ok then
			return nil, reason
		end
		return wait_for(function()
			return call("status").page == "WorldSelect"
		end, timeout or 20)
	end,
	tile = tile_at,
	tiles = function(x1, y1, x2, y2)
		return read("tiles", "tiles", { x1 = x1, y1 = y1, x2 = x2, y2 = y2 })
	end,
	find = function(item, limit)
		return read("find_tiles", "tiles", { item = item, limit = limit })
	end,
	ready_trees = function()
		return read("ready_trees", "tiles")
	end,
	objects = function()
		return read("objects", "objects")
	end,
	can_edit = function(x, y)
		return read("can_edit", "can_edit", { x = x, y = y })
	end,
	punch = function(x, y)
		return use(x, y, FIST)
	end,
	wrench = function(x, y)
		return use(x, y, WRENCH)
	end,
	place = function(x, y, item)
		return use(x, y, item)
	end,
	use = function(x, y)
		return use(x, y)
	end,
	activate = function(x, y)
		return send("activate", { x = x, y = y })
	end,
	break_block = function(x, y, timeout)
		local first, reason = tile_at(x, y)
		if not first then
			return nil, reason or "that tile is outside the world"
		end
		local layer = if first.fg ~= 0 then "fg" else "bg"
		if first[layer] == 0 then
			return true
		end
		local deadline = os.clock() + (timeout or 30)
		while os.clock() < deadline do
			local sent, why = use(x, y, FIST)
			if sent == nil then
				return nil, why
			end
			wait(0.05)
			local now, gone = tile_at(x, y)
			if not now then
				return nil, gone
			end
			if now[layer] ~= first[layer] then
				return true
			end
		end
		return false, "timed out"
	end,
	collect = function(uid)
		return send("collect", { uid = uid })
	end,
}

players = {
	list = function()
		return read("players", "players")
	end,
	get = function(who)
		local list, reason = read("players", "players")
		if not list then
			return nil, reason
		end
		for _, p in list do
			if p.net_id == who or (type(who) == "string" and string.lower(p.name) == string.lower(who)) then
				return p
			end
		end
		return nil, "no such player"
	end,
	wrench = function(net_id)
		return send("wrench_player", { net_id = net_id })
	end,
}

local function current_dialog()
	return read("dialog", "dialog")
end

-- Drop and trash open a dialog that asks how many. Without a count it stays open.
local function drop_or_trash(action, item, count)
	local before = current_dialog()
	if before then
		return nil, "close the open dialog first"
	end
	local ok, reason = act("hud", { action = action, item = item })
	if not ok or not count then
		return ok, reason
	end
	local field = wait_for(function()
		local open = current_dialog()
		for _, input in if open then open.inputs else {} do
			if input.name == "count" then
				return input.name
			end
		end
		return nil
	end, 5)
	if not field then
		-- The server explains a refusal on screen, for example near the white door.
		local hint = call("status").hint
		return false, if hint and hint ~= "" then hint else "the server did not ask how many"
	end
	ok, reason = act("dialog_set", { name = field, value = tostring(count) })
	if not ok then
		return nil, reason
	end
	return act("dialog_submit")
end

inventory = {
	items = function()
		return read("inventory", "items")
	end,
	selected = function()
		return read("inventory", "selected_item")
	end,
	count = function(item)
		local items, reason = read("inventory", "items")
		if not items then
			return nil, reason
		end
		for _, stack in items do
			if stack.item == item then
				return stack.amount
			end
		end
		return 0
	end,
	select = function(item)
		return read("select", "ok", { item = item })
	end,
	drop = function(item, count)
		return drop_or_trash("drop", item, count)
	end,
	trash = function(item, count)
		return drop_or_trash("trash", item, count)
	end,
	favourite = function(item)
		return act("hud", { action = "favourite", item = item })
	end,
}

chat = {
	send = function(text)
		return send("chat", { text = text })
	end,
	history = function(lines)
		return read("console", "lines", { lines = lines })
	end,
}

dialog = {
	current = current_dialog,
	wait = function(timeout)
		return wait_for(current_dialog, timeout or 10)
	end,
	set = function(name, value)
		return act("dialog_set", { name = name, value = tostring(value) })
	end,
	check = function(name, checked)
		return act("dialog_check", { name = name, checked = checked ~= false })
	end,
	click = function(name)
		return act("dialog_click", { name = name })
	end,
	submit = function()
		return act("dialog_submit")
	end,
	close = function()
		return act("dialog_close")
	end,
}

local function trade_command(text)
	return send("chat", { text = text })
end

trade = {
	state = function()
		return read("trade", "trade")
	end,
	start = function(net_id)
		return trade_command("/trade " .. net_id)
	end,
	offer = function(item)
		return trade_command("/offer " .. item)
	end,
	remove = function(item)
		return trade_command("/remove " .. item)
	end,
	accept = function()
		return trade_command("/accept")
	end,
	lock = function()
		return trade_command("/tradelock")
	end,
	cancel = function()
		return trade_command("/cancel")
	end,
}

net = {
	status = function()
		return call("net_status")
	end,
	send_text = function(text, kind)
		return act("net_text", { text = text, kind = kind or 2 })
	end,
	send_raw = function(bytes, reliable)
		local hex = string.gsub(bytes, ".", function(c)
			return string.format("%02x", string.byte(c))
		end)
		return act("net_raw", { hex = hex, reliable = reliable })
	end,
	send_packet = function(packet)
		return act("net_packet", table.clone(packet))
	end,
	inject = function(text)
		return act("net_inject", { text = text })
	end,
}

mods = {
	get = function()
		return call("mods")
	end,
	set = function(name, on)
		return act("mod_set", { name = name, on = on })
	end,
	set_value = function(name, value)
		return act("knob_set", { name = name, value = value })
	end,
	farm_area = function(x1, y1, x2, y2, mode)
		return act("farm", { x1 = x1, y1 = y1, x2 = x2, y2 = y2, mode = mode })
	end,
	farm_cycle = function(x1, y1, x2, y2, item, keep_seeds)
		if keep_seeds then
			local ok, reason = act("knob_set", { name = "KeepSeeds", value = keep_seeds })
			if not ok then
				return nil, reason
			end
		end
		return act("farm", { x1 = x1, y1 = y1, x2 = x2, y2 = y2, mode = "Cycle", item = item })
	end,
	farm_status = function()
		return read("mods", "farm")
	end,
	clear_farm = function()
		return act("farm", { clear = true })
	end,
	waypoints = function()
		return read("waypoints", "waypoints")
	end,
	add_waypoint = function(name)
		return act("waypoint_add", { name = name })
	end,
	remove_waypoint = function(name)
		return act("waypoint_remove", { name = name })
	end,
	recorder = function(action)
		return act("recorder", { action = action })
	end,
}

items = {
	get = function(id)
		return read("item", "item", { item = id })
	end,
	find = function(name, limit)
		return read("find_items", "items", { name = name, limit = limit })
	end,
}
