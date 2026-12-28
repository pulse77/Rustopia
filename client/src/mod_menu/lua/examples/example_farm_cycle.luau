-- Farms the selected block or seed in the area ten wide around the player, and reports.
-- Stand on the ground of your farm and select the block or its seed first.
local px, py = player.tile()
if not px then
	print("Enter a world first.")
	return
end

mods.farm_cycle(px - 5, py, px + 5, py, inventory.selected(), 5)
mods.set("AutoFarm", true) -- turned off again when this script is stopped

local last
while true do
	local farm = mods.farm_status()
	if farm and farm.status ~= last then
		last = farm.status
		print(farm.harvested, "harvested,", farm.planted, "planted:", last)
	end
	wait(5)
end
