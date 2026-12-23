-- Walks to every dropped item, nearest first. The client picks up what it touches.
local tried = {}

local function nearest()
	local px, py = player.tile()
	local best, distance
	for _, drop in world.objects() or {} do
		local d = math.abs(drop.tile_x - px) + math.abs(drop.tile_y - py)
		if not tried[drop.uid] and (not best or d < distance) then
			best, distance = drop, d
		end
	end
	return best
end

if not player.tile() then
	print("Enter a world first.")
	return
end

local drop = nearest()
while drop do
	tried[drop.uid] = true
	local arrived, reason = player.walk_to(drop.tile_x, drop.tile_y)
	print(drop.amount, "x", drop.name, if arrived then "reached" else reason)
	wait(0.3)
	drop = nearest()
end
print("No more drops to try.")
