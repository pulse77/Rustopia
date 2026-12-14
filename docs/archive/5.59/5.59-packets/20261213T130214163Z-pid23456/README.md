# Legacy Grow ID sign-in observed in the 5.62 Windows client

The screenshot shows the Grow ID form. The capture starts showing authentication at the game connection, after the client already has a token. It does not show the form submission. Legacy describes the account option here. The game reports 5.62 and protocol 228 despite the historical folder name.

| Sequence | Observation |
| --- | --- |
| 2–3 | After a server hello, the first outgoing type 2 message includes a populated ltoken. No separate username or password field appears here. |
| 4–7 | OnSendToServer redirects the client. A second connection and hello follow. |
| 8 | The second type 2 message contains the exact displayed Grow ID as readable text in tankIDName. The tankIDPass field is present with zero bytes of value. User and transfer token fields are populated. |
| 13–16 | The server sends the logon acceptance callback, followed by Authenticated equal to 1 and Authentication_error equal to 0. The client sends enter_game. |

The initial token passes strict Base64 decoding. This only identifies its outer representation. It does not establish that the token contains a password, how credentials were submitted, how the server verified them, or whether this session reused a previous sign-in. The readable name was observed at the application boundary. Transport protection cannot be inferred from this alone. The local save format is a separate issue.

The [capture boundary](../../../../../tools/packet-capture/README.md) excludes HTTP and TLS. Establishing the form encoding would require separate evidence from the sign-in component, such as a redacted request schema with field names and content type. No credential or token values are included here.

## Evidence

Local source under %LOCALAPPDATA%/GrowtopiaRewrite/analysis/5.59-packets/20261213T130214163Z-pid23456, files events.jsonl and packets.bin. The repository integrity checker reported 73 packets (7 sent and 66 received), two connection events and zero dropped, invalid or write-error records. Payload SHA-256 is 179354a386dc67191a5e49c768e6af277872bce7b6f33e7e52bb43bb12651127.

## Follow-up investigation of the sign-in boundary

The clock below starts at the first recorded ENet connection event. It does not measure time from clicking Connect. Times are rounded from the event counter difference divided by the session counter frequency.

| Elapsed | Observation in PID 23456 |
| --- | --- |
| 102 ms | First hello and token-bearing client message |
| 204 ms | Server redirect |
| 323 ms | Second connection event |
| 425 ms | Second hello |
| 504 ms | Account identity and transfer information sent |
| 625 ms | Logon acceptance callback and a separate PLAYER.AUTHENTICATION analytics event reporting success |
| 2,277 ms | Client requests game entry |

The analytics event reports the outcome. There is no evidence that the event itself grants access. The game entry request occurs about 1.65 seconds after acceptance and does not measure password validation time.

The same initial redirect and acceptance pattern appears in four earlier December 13 captures (PIDs 25072, 19468, 9640 and 1240). The latter three report dropped records, so only the observed milestones are compared. The immediately preceding PID 3256 folder contains 34 packet records, no connection event and no clean stop marker. It cannot establish what happened before this login.

### Unresolved stages

- Form entry and submission. The screenshot establishes that a form was displayed. It does not show whether a local component or a hosted page handles submission, or what transformation, if any, is applied to the password.
- Session creation. A token is already present in the first client message. Fresh issuance, resumption and intermediary authentication remain indistinguishable here.
- Verification. Neither the verification method nor server-side storage can be inferred from an empty game-protocol password field.
- Reproduction. The private guest fixture tests gameplay after guest admission. It provides no evidence of legacy password authentication. For a controlled implementation, test fresh sign-in, rejection, session resumption and expiry independently with synthetic accounts and a mock identity service.

Evidence comes from local packet records and the capture logger documentation. No Ghidra or Hydra analysis, live sign-in, or credential replay was performed.
