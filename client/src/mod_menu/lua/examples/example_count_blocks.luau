-- Counts the blocks in this world and lists the ten most common. Works on any server.
local tiles, reason = world.tiles()
if not tiles then
	print(reason)
	return
end

local counts = {}
for _, tile in tiles do
	if tile.fg ~= 0 then
		counts[tile.fg] = (counts[tile.fg] or 0) + 1
	end
end

local list = {}
for id, count in counts do
	table.insert(list, { id = id, count = count })
end
table.sort(list, function(a, b)
	return a.count > b.count
end)
for i = 1, math.min(10, #list) do
	local item = items.get(list[i].id)
	print(list[i].count, "x", if item then item.name else list[i].id)
end
