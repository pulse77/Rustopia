-- Places the selected block beside the player and breaks it again, ten times.
-- Select a block in the inventory first.
local ROUNDS = 10

local item = inventory.selected()
local px, py = player.tile()
if not px or not item or (inventory.count(item) or 0) == 0 then
	print("Enter a world and select a block first.")
	return
end

local x, y = px + 1, py
for round = 1, ROUNDS do
	-- Placing is refused until the build delay has passed, so try until the tile changes.
	local placed = script.wait_for(function()
		local tile = world.tile(x, y)
		if tile and tile.fg ~= 0 then
			return true
		end
		world.place(x, y, item)
		return false
	end, 5)
	if not placed then
		print("Could not place a block at", x, y)
		return
	end
	local broken, reason = world.break_block(x, y, 15)
	if not broken then
		print("Could not break it:", reason)
		return
	end
	print("Round", round, "of", ROUNDS)
end
