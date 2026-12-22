-- Shows packets in both directions, except movement and keepalives. Works on any server.
local function show(arrow)
	return function(packet)
		local routine = string.find(packet.text, "^keepalive") or string.find(packet.text, "^update")
		if not packet.movement and not routine then
			print(arrow, packet.size, "bytes", packet.text)
		end
	end
end
script.on("packet_in", show("<-"))
script.on("packet_out", show("->"))
print("Watching packets. Press Stop to end.")
