# Legacy Grow ID sign-in observed in the 5.62 Windows client

The screenshot shows the Grow ID form. The capture starts showing authentication at the game connection, after the client already has a token. It does not show the form submission. Legacy describes the account option here. The game reports 5.62 and protocol 228 despite the historical folder name.

| Sequence | Observation |
| --- | --- |
| 2–3 | After a server hello, the first outgoing type 2 message includes a populated ltoken. No separate username or password field appears here. |
| 4–7 | OnSendToServer redirects the client. A second connection and hello follow. |
| 8 | The second type 2 message contains the exact displayed Grow ID as readable text in tankIDName. The tankIDPass field is present with zero bytes of value. User and transfer token fields are populated. |
| 13–16 | The server sends the logon acceptance callback, followed by Authenticated equal to 1 and Authentication_error equal to 0. The client sends enter_game. |

The initial token passes strict Base64 decoding. This only identifies its outer representation. It does not establish that the token contains a password, how credentials were submitted, how the server verified them, or whether this session reused a previous sign-in. The readable name was observed at the application boundary. Transport protection cannot be inferred from this alone. The local save format is a separate issue.

The [capture boundary](../../../packet-capture/README.md) excludes HTTP and TLS. Establishing the form encoding would require separate evidence from the sign-in component, such as a redacted request schema with field names and content type. No credential or token values are included here.

## Evidence

Local source under %LOCALAPPDATA%/GrowtopiaRewrite/analysis/5.59-packets/20261213T130214163Z-pid23456, files events.jsonl and packets.bin. The repository integrity checker reported 73 packets (7 sent and 66 received), two connection events and zero dropped, invalid or write-error records. Payload SHA-256 is 179354a386dc67191a5e49c768e6af277872bce7b6f33e7e52bb43bb12651127.
