-- Answers "!ping" in chat, at most once every five seconds, and counts the answers.
local last = -5

script.on("chat", function(line)
	if not string.find(line, "!ping", 1, true) or os.clock() - last < 5 then
		return
	end
	last = os.clock()
	local count = script.storage.get("answers", 0) + 1
	script.storage.set("answers", count)
	chat.send("pong " .. count)
end)

print("Waiting for !ping. Press Stop to end.")
