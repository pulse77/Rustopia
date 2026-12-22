-- Walks to every tree that is ready and harvests it.
local trees, reason = world.ready_trees()
if not trees then
	print(reason)
	return
end
print(#trees, "trees are ready")

for _, tree in trees do
	-- The path may end beside the tree, which is close enough to punch it.
	player.walk_to(tree.x, tree.y)
	local done, why = world.break_block(tree.x, tree.y, 5)
	print("Tree at", tree.x, tree.y, if done then "harvested" else why)
end
