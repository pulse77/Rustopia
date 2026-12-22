-- Breaks every block in the 3x3 area to the right of the player that can be edited.
local px, py = player.tile()
if not px then
	print("Enter a world first.")
	return
end

for _, tile in world.tiles(px + 1, py - 1, px + 3, py + 1) or {} do
	if tile.fg ~= 0 and world.can_edit(tile.x, tile.y) then
		local broken, reason = world.break_block(tile.x, tile.y, 10)
		print(tile.x, tile.y, if broken then "broken" else reason)
		if broken == nil then
			return
		end
	end
end
