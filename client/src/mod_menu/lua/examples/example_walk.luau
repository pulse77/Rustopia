-- Walks ten tiles to the right and back.
local x, y = player.tile()
if not x then
	print("Enter a world first.")
	return
end

for _, target in { x + 10, x } do
	local arrived, reason = player.walk_to(target, y)
	print("Walk to", target, y, if arrived then "done" else reason)
end
