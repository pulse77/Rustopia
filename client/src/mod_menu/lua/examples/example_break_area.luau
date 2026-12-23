-- Breaks the blocks you may edit in the area 2 wide and 3 high to the right of the player.
local px, py = player.tile()
if not px then
	print("Enter a world first.")
	return
end

for _, tile in world.tiles(px + 1, py - 1, px + 2, py + 1) or {} do
	if tile.fg ~= 0 and world.can_edit(tile.x, tile.y) then
		local broken, reason = world.break_block(tile.x, tile.y, 10)
		print(tile.x, tile.y, if broken then "broken" else reason)
		if broken == nil then
			return
		end
	end
end
