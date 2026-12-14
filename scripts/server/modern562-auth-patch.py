"""MIT licensed. Add the synthetic loopback identity provider to a copied modern fixture."""
from pathlib import Path
import sys
root = Path(sys.argv[1]).resolve()
if root.name != 'fixture-source' or 'modern559' not in str(root):
    raise SystemExit('Expected an isolated modern559 fixture-source')

def edit(name, old, new):
    path = root / name
    text = path.read_text()
    count = text.count(old)
    if count != 1:
        raise SystemExit(f'{name}: expected one insertion, found {count}: {old[:80]}')
    path.write_text(text.replace(old, new))

# The header must be available before session.hpp is included.
edit('main.cpp', '#include "gameplay.hpp"', '#include "gameplay.hpp"\n#include "mock_auth.hpp"')

# Redact mock-auth request bodies from the capture (synthetic credentials are
# still not written to logs) and answer them before discovery/assets.
edit('main.cpp', r'''            traffic::capture.event("http_rx_chunk", http_context + ",\"size\":" + std::to_string(count)
                + ",\"raw_hex\":" + traffic::quote(traffic::hex(reinterpret_cast<unsigned char*>(buffer), count)));
            request.append(buffer, count);''', r'''            request.append(buffer, count);
            const bool mock_auth_chunk = request.find("/mock-auth/") != std::string::npos;
            traffic::capture.event("http_rx_chunk", http_context + ",\"size\":" + std::to_string(count)
                + (mock_auth_chunk ? "" : ",\"raw_hex\":" + traffic::quote(traffic::hex(reinterpret_cast<unsigned char*>(buffer), count))));''')
edit('main.cpp', r'''        traffic::capture.event("http_request", http_context + ",\"complete\":" + (request_complete ? "true" : "false")
            + ",\"size\":" + std::to_string(request.size()) + ",\"request\":" + traffic::quote(request));''', r'''        std::string captured_request = request;
        if (request.find("/mock-auth/") != std::string::npos) {
            const auto split = request.find("\r\n\r\n");
            if (split != std::string::npos) captured_request = request.substr(0, split + 4) + "<mock-auth body redacted>";
        }
        traffic::capture.event("http_request", http_context + ",\"complete\":" + (request_complete ? "true" : "false")
            + ",\"size\":" + std::to_string(request.size()) + ",\"request\":" + traffic::quote(captured_request));''')
edit('main.cpp', r'''        bool discovery = (method == "GET" || method == "POST") && lower == "/growtopia/server_data.php";
        std::string body = discovery ? "server|127.0.0.1\nport|" + std::to_string(options.port)
            + "\ntype|1\nbeta_server|127.0.0.1\nbeta_port|" + std::to_string(options.port)
            + "\nbeta_type|1\nmeta|localhost\nRTENDMARKERBS1001\n" : "Local login listener: unknown discovery path.\n";
        bool asset=false;''', r'''        const auto body_start = request.find("\r\n\r\n");
        const std::string request_body = body_start == std::string::npos ? "" : request.substr(body_start + 4);
        const bool mock_auth = (method == "POST" || method == "GET") && lower.rfind("/mock-auth/", 0) == 0;
        bool discovery = (method == "GET" || method == "POST") && lower == "/growtopia/server_data.php";
        std::string body;
        if (mock_auth) body = mock_auth_handle(method, path, request_body);
        else body = discovery ? "server|127.0.0.1\nport|" + std::to_string(options.port)
            + "\ntype|1\nbeta_server|127.0.0.1\nbeta_port|" + std::to_string(options.port)
            + "\nbeta_type|1\nmeta|localhost\nRTENDMARKERBS1001\n" : "Local login listener: unknown discovery path.\n";
        bool asset=false;''')
edit('main.cpp', r'''        log("HTTP " + printable(method) + " " + printable(path) + (discovery ? " -> discovery 200" : (asset ? " -> asset 200 bytes="+std::to_string(body.size()) : " -> 404 missing/unsupported path")));
        std::string response = std::string("HTTP/1.1 ") + ((discovery||asset) ? "200 OK" : "404 Not Found")
            + "\r\nContent-Type: " + (asset?"application/octet-stream":"text/plain")+"\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: "''', r'''        log("HTTP " + printable(method) + " " + printable(path) + (mock_auth ? " -> mock-auth 200" : (discovery ? " -> discovery 200" : (asset ? " -> asset 200 bytes="+std::to_string(body.size()) : " -> 404 missing/unsupported path"))));
        std::string response = std::string("HTTP/1.1 ") + ((mock_auth||discovery||asset) ? "200 OK" : "404 Not Found")
            + "\r\nContent-Type: " + (mock_auth?"application/json":(asset?"application/octet-stream":"text/plain"))+"\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: "''')


# Diagnostic captures must not retain the identity session token or HTTP
# credentials. Raw game packets and decoded text both use this masker.
edit('traffic_log.hpp', r'''    return key=="tankidname" || key=="tankidpass" || key=="logon"
        || key=="password" || key=="verify" || key=="growid";''', r'''    return key=="tankidname" || key=="tankidpass" || key=="logon"
        || key=="password" || key=="verify" || key=="growid"
        || key=="ltoken" || key=="token" || key=="uuidtoken" || key=="username";''')


edit('main.cpp', r'''        traffic::capture.event("http_tx", http_context + ",\"size\":" + std::to_string(response.size())
            + ",\"socket_bytes_sent\":" + std::to_string(offset)
            + ",\"raw_hex\":" + traffic::quote(traffic::hex(reinterpret_cast<const unsigned char*>(response.data()), response.size())));''', r'''        traffic::capture.event("http_tx", http_context + ",\"size\":" + std::to_string(response.size())
            + ",\"socket_bytes_sent\":" + std::to_string(offset)
            + (mock_auth ? "" : ",\"raw_hex\":" + traffic::quote(traffic::hex(reinterpret_cast<const unsigned char*>(response.data()), response.size()))));''')

# Login handler: accept ltoken, validate the fixture session, and confirm the
# account identity without sending a password to the game protocol.
edit('session.hpp', 'bool login=f.count("requestedName") || f.count("tankIDName");',
     'bool login=f.count("requestedName") || f.count("tankIDName") || f.count("ltoken");')
edit('session.hpp', r'''        const auto requested_id=field(f,"tankIDName");
        const auto password=field(f,"tankIDPass");
        const GrowAccount* account=nullptr;''', r'''        const auto requested_id=field(f,"tankIDName");
        const auto password=field(f,"tankIDPass");
        const bool token_login=f.count("ltoken")!=0;
        std::string mock_account, mock_code, mock_message;
        if(token_login && !mock_auth_validate(field(f,"ltoken"), mock_account, mock_code, mock_message)) {
            say(peer, mock_message);
            send_text(peer,3,"action|logon_fail\n");
            transition(peer,s,Phase::blocked,"mock auth rejected: "+mock_code);
            return;
        }
        const GrowAccount* account=nullptr;''')
edit('session.hpp', r'''        if(account) set_grow_id(peer,s,*account);
        else {
            s.name=safe_name(field(f,"requestedName"));
            auto door=field(f,"doorID"), prefix=travel::world()+":";
            if(travel::other_port() && door.rfind(prefix,0)==0) {
                s.name=safe_name(door.substr(prefix.size()));
                s.travel_arrival=true;
            }
        }''', r'''        if(token_login) {
            MockAuthAccount auth_account{};
            if(!mock_auth_account_by_name(mock_account, auth_account)) {
                say(peer,"Synthetic account is missing.");
                send_text(peer,3,"action|logon_fail\n");
                transition(peer,s,Phase::blocked,"mock account missing");
                return;
            }
            s.name=auth_account.name;
            s.grow_id=auth_account.name;
            s.account_id=auth_account.id;
        } else if(account) set_grow_id(peer,s,*account);
        else {
            s.name=safe_name(field(f,"requestedName"));
            auto door=field(f,"doorID"), prefix=travel::world()+":";
            if(travel::other_port() && door.rfind(prefix,0)==0) {
                s.name=safe_name(door.substr(prefix.size()));
                s.travel_arrival=true;
            }
        }''')
edit('session.hpp', r'''        call(peer,{wire::Variant::str(options.login_callback_for(field(f,"game_version"))),wire::Variant::uint(items.checksum),
            wire::Variant::str(cdn),wire::Variant::str("/"),wire::Variant::str(""),
            wire::Variant::str("proto="+std::to_string(options.server_protocol)+"|")});
        transition(peer,s,Phase::accepted,std::string(account?"GrowID=":"guest=")+s.name+" item-hash="+std::to_string(items.checksum));''', r'''        if(token_login) {
            const auto accept_delay = mock_auth_accept_delay_ms().load();
            if(accept_delay) Sleep(static_cast<DWORD>(std::min<unsigned long long>(accept_delay, 8000)));
        }
        const std::string callback = token_login
            ? "OnSuperMainStartAcceptLogonHrdxs47254722215a"
            : options.login_callback_for(field(f,"game_version"));
        call(peer,{wire::Variant::str(callback),wire::Variant::uint(items.checksum),
            wire::Variant::str(cdn),wire::Variant::str("/"),wire::Variant::str(""),
            wire::Variant::str("proto="+std::to_string(options.server_protocol)+"|")});
        if(token_login && !mock_auth_suppress_confirmation().load()) {
            const std::string confirmed = mock_auth_confirm_mismatch().load() ? "WrongAccount" : s.name;
            call(peer,{wire::Variant::str("SetHasGrowID"),wire::Variant::sint(1),wire::Variant::str(confirmed)});
        }
        transition(peer,s,Phase::accepted,std::string(token_login?"token=":(account?"GrowID=":"guest="))+s.name+" item-hash="+std::to_string(items.checksum));''')
print(f'patched synthetic auth fixture: {root}')
