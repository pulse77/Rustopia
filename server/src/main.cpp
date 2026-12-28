#include "platform.hpp"
#include <enet/enet.h>
#include <algorithm>
#include <atomic>
#include <chrono>
#include <climits>
#include <cmath>
#include <cctype>
#include <filesystem>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <map>
#include <mutex>
#include <sstream>
#include <string>
#include <stdexcept>
#include <thread>
#include <vector>
#include "protocol.hpp"
#include "test_report.hpp"
#include "traffic_log.hpp"
#include "native_enet.hpp"
#include "items.hpp"
#include "modern_travel.hpp"
#include "gameplay.hpp"
#include "mock_auth.hpp"

static std::atomic<bool> running{true};
static std::mutex log_mutex;
static std::ofstream log_file;

static void log(const std::string& message) {
    const auto [t,ms]=platform::now(false);
    std::ostringstream out;
    out << std::setfill('0') << std::setw(4) << t.tm_year+1900 << '-' << std::setw(2) << t.tm_mon+1
        << '-' << std::setw(2) << t.tm_mday << ' ' << std::setw(2) << t.tm_hour << ':'
        << std::setw(2) << t.tm_min << ':' << std::setw(2) << t.tm_sec << '.'
        << std::setw(3) << ms << " " << message;
    std::lock_guard<std::mutex> lock(log_mutex);
    std::cout << out.str() << std::endl;
    if (log_file) { log_file << out.str() << '\n'; log_file.flush(); }
    traffic::capture.note(message);
}

static std::string printable(const std::string& value) {
    std::ostringstream out;
    for (unsigned char c : value) {
        if (c >= 32 && c <= 126) out << c;
        else out << "\\x" << std::hex << std::setfill('0') << std::setw(2) << unsigned(c);
    }
    return out.str();
}

static std::map<std::string, std::string> log_fields(const std::string& text, std::vector<std::string>& trade_items) {
    std::map<std::string, std::string> fields;
    std::istringstream input(text);
    std::string line;
    while (std::getline(input, line)) {
        if (!line.empty() && line.back() == '\r') line.pop_back();
        const auto split = line.find('|');
        if (split == std::string::npos) continue;
        const auto key = line.substr(0, split), value = line.substr(split + 1);
        if(key=="item") trade_items.push_back(value);
        fields[key] = value;
    }
    return fields;
}

static uint32_t read_u32(const unsigned char* p) {
    return uint32_t(p[0]) | (uint32_t(p[1]) << 8) | (uint32_t(p[2]) << 16) | (uint32_t(p[3]) << 24);
}

// Self-test capture: when set, outgoing packets are recorded instead of sent.
static std::vector<std::pair<ENetPeer*, std::vector<unsigned char>>>* test_outbox = nullptr;

static bool send_text(ENetPeer* peer, uint32_t type, const std::string& text) {
    std::vector<unsigned char> bytes(4 + text.size() + 1, 0);
    for (int i = 0; i < 4; ++i) bytes[i] = static_cast<unsigned char>(type >> (8 * i));
    std::copy(text.begin(), text.end(), bytes.begin() + 4);
    if (test_outbox) { test_outbox->emplace_back(peer, bytes); return true; }
    ENetPacket* packet = enet_packet_create(bytes.data(), bytes.size(), ENET_PACKET_FLAG_RELIABLE);
    if (!packet) return false;
    if (enet_peer_send(peer, 0, packet) != 0) { enet_packet_destroy(packet); return false; }
    traffic::capture.packet("tx_queued", peer, 0, ENET_PACKET_FLAG_RELIABLE, bytes.data(), bytes.size());
    return true;
}

static std::string endpoint(ENetPeer* peer) {
    char ip[64] = {};
    enet_address_get_host_ip(&peer->address, ip, sizeof(ip));
    return std::string(ip) + ':' + std::to_string(peer->address.port);
}

struct Options {
    int port = 17236, http_port = 17237;
    bool crc=true, compression=true, self_test=false, check_items=false, parity_control=false;
    std::string items_path, assets_path, capture_dir, data_dir;
    // Acceptance feature setting, independent of the client's protocol 228.
    int server_protocol = 228;
    unsigned discovery_proto = 0;
};

static void send_bytes(ENetPeer* peer, const wire::Bytes& bytes) {
    if (test_outbox) { test_outbox->emplace_back(peer, std::vector<unsigned char>(bytes.begin(), bytes.end())); return; }
    ENetPacket* packet = enet_packet_create(bytes.data(), bytes.size(), ENET_PACKET_FLAG_RELIABLE);
    if (!packet) throw std::runtime_error("ENet allocation failed");
    if (enet_peer_send(peer, 0, packet) != 0) {
        enet_packet_destroy(packet); throw std::runtime_error("ENet send failed");
    }
    traffic::capture.packet("tx_queued", peer, 0, ENET_PACKET_FLAG_RELIABLE, bytes.data(), bytes.size());
}

#include "app_ping.hpp"
#include "session.hpp"
#include "autosave.hpp"
#include "parity_control.hpp"
#include "world_store_test.hpp"
#include "player_store_test.hpp"
#include "self_test.hpp"
#include "side_systems_test.hpp"
#include "dialogs_test.hpp"
#include "families_test.hpp"
#include "tiles_machines_test.hpp"
#include "native_login_test.hpp"
#include "parity_control_test.hpp"

static std::string capture_context(const Session& s) {
    const auto inventory = s.inventory.serialize();
    return "{\"phase\":" + traffic::quote(phase_name(s.phase)) + ",\"player_id\":" + std::to_string(s.id)
        + ",\"name\":" + traffic::quote(s.name) + ",\"country\":" + traffic::quote(s.country)
        + ",\"world\":" + traffic::quote(s.world_name)
        + ",\"position\":[" + traffic::number(s.x) + ',' + traffic::number(s.y)
        + "],\"inventory_wire_hex\":" + traffic::quote(traffic::hex(inventory.data(), inventory.size()))
        + ",\"respawn_at_ms\":" + std::to_string(s.respawn_at) + '}';
}

static bool asset_body(const Options& options,const std::string& path,std::string& body) {
    if(options.assets_path.empty() || path.empty() || path[0]!='/') return false;
    std::string decoded;
    for(size_t i=1;i<path.size();++i) {
        unsigned char c=path[i];
        if(c=='%') {
            if(i+2>=path.size()) return false;
            auto hex=[](char c)->int { if(c>='0'&&c<='9') return c-'0'; if(c>='a'&&c<='f') return c-'a'+10; if(c>='A'&&c<='F') return c-'A'+10; return -1; };
            int a=hex(path[i+1]), b=hex(path[i+2]); if(a<0||b<0) return false;
            c=static_cast<unsigned char>(a*16+b); i+=2;
        }
        if(c<32 || c==127 || c=='\\' || c==':') return false;
        decoded+=char(c);
    }
    // Keep the URL relative to assets_path even for //game/... requests.
    const auto first_component=decoded.find_first_not_of('/');
    if(first_component==std::string::npos) return false;
    decoded.erase(0,first_component);
    auto relative=std::filesystem::path(decoded);
    if(relative.is_absolute()) return false;
    for(const auto& part:relative) if(part=="..") return false;
    std::string ext=relative.extension().string();
    for(char& c:ext) c=char(std::tolower(static_cast<unsigned char>(c)));
    if(ext!=".rttex" && ext!=".wav" && ext!=".mp3" && ext!=".ogg" && ext!=".png") return false;
    std::error_code error;
    auto root=std::filesystem::canonical(options.assets_path,error); if(error) return false;
    auto file=std::filesystem::canonical(root/relative,error);
    // Item textures may be requested by basename; the installed game keeps these in game/.
    if(error && relative.parent_path().empty()) file=std::filesystem::canonical(root/"game"/relative,error);
    if(error) return false;
    auto fi=file.begin();
    for(auto ri=root.begin();ri!=root.end();++ri,++fi) {
        if(fi==file.end()) return false;
        std::string a=ri->string(),b=fi->string();
        for(char& c:a) c=char(std::tolower(static_cast<unsigned char>(c)));
        for(char& c:b) c=char(std::tolower(static_cast<unsigned char>(c)));
        if(a!=b) return false;
    }
    if(!std::filesystem::is_regular_file(file,error) || error) return false;
    auto n=std::filesystem::file_size(file,error); if(error || n>wire::max_payload) return false;
    std::ifstream stream(file,std::ios::binary); if(!stream) return false;
    body.resize(size_t(n));
    return !n || bool(stream.read(body.data(),std::streamsize(n)));
}

// Capture byte counts only. HTTP authentication bodies and cookies stay private.
static void http_loop(platform::Socket listener, const Options options) {
    uint64_t request_id = 0;
    while (running && traffic::capture.ok()) {
        const int ready = platform::wait_readable(listener, 200);
        if (ready < 0) { log("HTTP select error=" + std::to_string(platform::socket_error())); running = false; break; }
        if (!ready) continue;
        sockaddr_in remote{}; platform::SocketLength remote_size = sizeof(remote);
        platform::Socket client = accept(listener, reinterpret_cast<sockaddr*>(&remote), &remote_size);
        if (client == platform::no_socket) continue;
        const auto id = ++request_id;
        const std::string http_context = "\"request_id\":" + std::to_string(id)
            + ",\"endpoint\":" + traffic::quote(std::string(inet_ntoa(remote.sin_addr))+":"+std::to_string(ntohs(remote.sin_port)));
        platform::time_out(client, 2000);
        std::string request;
        char buffer[1024];
        size_t expected = 0;
        bool request_complete = false;
        while (request.size() < 1024*1024) {
            const auto count = recv(client, buffer, sizeof(buffer), 0);
            if (count <= 0) break;
            request.append(buffer, count);
            const auto headers_end = request.find("\r\n\r\n");
            if (headers_end == std::string::npos) {
                if (request.size() >= 16384) break;
                continue;
            }
            if (!expected) {
                expected = headers_end+4;
                std::istringstream headers(request.substr(0, headers_end)); std::string line;
                while (std::getline(headers, line)) {
                    const auto colon = line.find(':');
                    if (colon == std::string::npos) continue;
                    auto key = line.substr(0, colon);
                    for (char& c : key) c = char(std::tolower(static_cast<unsigned char>(c)));
                    if (key == "content-length") {
                        std::istringstream length(line.substr(colon+1)); size_t body_size = 0;
                        if (!(length >> body_size) || body_size > 1024*1024-expected) { expected = 1024*1024+1; break; }
                        expected += body_size;
                    }
                }
            }
            if (expected > 1024*1024) break;
            if (request.size() >= expected) { request_complete = true; break; }
        }
        if(!request_complete) { platform::close_socket(client); continue; }
        traffic::capture.event("http_request", http_context + ",\"size\":" + std::to_string(request.size()));
        std::istringstream first(request.substr(0, request.find("\r\n")));
        std::string method, target;
        first >> method >> target;
        const std::string path = target.substr(0, target.find('?'));
        std::string lower = path;
        for (char& c : lower) c = static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
        const auto body_start = request.find("\r\n\r\n");
        const std::string request_body = body_start == std::string::npos ? "" : request.substr(body_start + 4);
        const bool mock_auth = (method == "POST" || method == "GET") && lower.rfind("/mock-auth/", 0) == 0;
        bool discovery = (method == "GET" || method == "POST") && lower == "/growtopia/server_data.php";
        std::string body;
        const bool parity = parity_control::handle(options.parity_control, method, path, (ntohl(remote.sin_addr.s_addr) >> 24) == 127, request_body, body);
        if (parity) {}
        else if (mock_auth) body = mock_auth_handle(method, path, request_body);
        else body = discovery ? "server|127.0.0.1\nport|" + std::to_string(options.port)
            + "\ntype|1\nbeta_server|127.0.0.1\nbeta_port|" + std::to_string(options.port)
            + "\nbeta_type|1\nmeta|localhost\nproto|"+std::to_string(options.discovery_proto)
            + "\nloginurl|127.0.0.1:"+std::to_string(options.http_port)
            + "\nendpoint|/mock-auth/login\nchecktoken|mock-auth/validate\nRTENDMARKERBS1001\n" : "Local login listener: unknown discovery path.\n";
        bool asset=false;
        if(!parity && !mock_auth && !discovery && method=="GET") {
            try { asset=asset_body(options,path,body); }
            catch(const std::exception& e) { log(std::string("HTTP asset read failed: ")+e.what()); }
            if(!asset) body="Asset unavailable in the configured local game folder.\n";
        }
        log("HTTP " + printable(method) + " " + printable(path) + (parity ? " -> parity control 200" : mock_auth ? " -> mock-auth 200" : (discovery ? " -> discovery 200" : (asset ? " -> asset 200 bytes="+std::to_string(body.size()) : " -> 404 missing/unsupported path"))));
        std::string response = std::string("HTTP/1.1 ") + ((parity||mock_auth||discovery||asset) ? "200 OK" : "404 Not Found")
            + "\r\nContent-Type: " + (parity||mock_auth?"application/json":(asset?"application/octet-stream":"text/plain"))+"\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: "
            + std::to_string(body.size()) + "\r\n\r\n" + body;
        size_t offset = 0;
        while (offset < response.size()) {
            const auto count = send(client, response.data() + offset, static_cast<int>(response.size() - offset), 0);
            if (count <= 0) break;
            offset += count;
        }
        traffic::capture.event("http_tx", http_context + ",\"size\":" + std::to_string(response.size())
            + ",\"socket_bytes_sent\":" + std::to_string(offset));
        platform::end_sending(client);
        platform::close_socket(client);
    }
    platform::close_socket(listener);
}

static platform::Socket start_http(int port) {
    platform::Socket listener = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    if (listener == platform::no_socket) return platform::no_socket;
    platform::own_port(listener);
    sockaddr_in address{};
    address.sin_family = AF_INET;
    address.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    address.sin_port = htons(static_cast<uint16_t>(port));
    if (bind(listener, reinterpret_cast<sockaddr*>(&address), sizeof(address)) != 0 || listen(listener, 8) != 0) {
        const int error = platform::socket_error(); platform::close_socket(listener); platform::set_socket_error(error); return platform::no_socket;
    }
    return listener;
}

static bool configure(ENetHost* host, const Options& options) {
    host->intercept=native_enet::receive;
    if (options.crc) host->checksum = enet_crc32;
    return !options.compression || enet_host_compress_with_range_coder(host) == 0;
}

static void usage() {
    std::cout<<"growtopia-server [--items <v27 items.dat>] [--assets <directory>]\n"
        "  [--port 17236] [--http-port 17237|0] [--data <directory>] [--capture-dir <private directory>]\n"
        "  [--self-test] [--check-items] [--no-crc] [--no-compression] [--flat-worlds]\n"
        "  [--mod GROWID] [--smod GROWID] [--test-server] [--no-events] [--holiday 0-12|name]\n"
        "  [--autoholiday 0-8] [--rate-min-seconds N] [--balloon-warz off|prep|war|ended]\n"
        "  [--parity-control]\n";
}

int main(int argc, char** argv) {
    Options options;
    try {
        for (int i = 1; i < argc; ++i) {
            std::string arg = argv[i];
            if (arg == "--help" || arg == "-h") { usage(); return 0; }
            if (arg == "--no-crc") options.crc = false;
            else if (arg == "--no-compression") options.compression = false;
            else if (arg == "--self-test") options.self_test=true;
            else if (arg == "--check-items") options.check_items=true;
            else if (arg == "--parity-control") options.parity_control=true;
            else if (arg == "--flat-worlds") worlds.generate=false;
            else if (side::option(arg,i,argc,argv)) {}
            else if (arg=="--growch") { if(++i>=argc || !growch::set_state(argv[i])) throw std::runtime_error("--growch needs \"<size> <gifts so far> <gifts needed>\""); }
            else if (arg=="--balloon-warz") { if(++i>=argc || !faction_warz::force(argv[i])) throw std::runtime_error("--balloon-warz needs off, prep, war or ended"); }
            else if (arg=="--items" && i+1<argc) options.items_path=argv[++i];
            else if (arg=="--assets" && i+1<argc) options.assets_path=argv[++i];
            else if (arg=="--data" && i+1<argc) options.data_dir=argv[++i];
            else if (arg=="--capture-dir" && i+1<argc) options.capture_dir=argv[++i];
            else if ((arg=="--accept-proto" || arg=="--discovery-proto") && i+1<argc) {
                std::string value=argv[++i]; size_t consumed=0;
                int proto=std::stoi(value,&consumed);
                if(consumed!=value.size() || proto<0 || proto>65535) throw std::runtime_error("Invalid protocol setting");
                if(arg=="--accept-proto") options.server_protocol=proto;
                else options.discovery_proto=unsigned(proto);
            }
            else if ((arg == "--port" || arg == "--http-port") && i + 1 < argc) {
                std::string value = argv[++i]; size_t consumed = 0;
                int port = std::stoi(value, &consumed);
                if (consumed != value.size() || port < (arg == "--port" ? 1 : 0) || port > 65535) throw std::runtime_error("Invalid port");
                if (arg == "--port") options.port = port; else options.http_port = port;
            } else throw std::runtime_error("Unknown or incomplete argument: " + arg);
        }
        if(const auto base=platform::app_data(); !base.empty()) {
            if(options.items_path.empty()) options.items_path=(base/"Growtopia/cache/items.dat").string();
            if(options.assets_path.empty() && std::filesystem::is_directory(base/"Growtopia/game"))
                options.assets_path=(base/"Growtopia").string();
            if(options.data_dir.empty()) options.data_dir=(base/"GrowtopiaRewrite/server").string();
        }
    } catch (const std::exception& e) { std::cerr << e.what() << '\n'; usage(); return 1; }
    if(options.self_test) {
        run_test("transport",transport_test); run_test("world store",world_store_test); run_test("player store",player_store_test);
        run_test("side systems",side_self_test); run_test("server",self_test); run_test("dialogs",dialogs_test);
        run_test("families",families_test); run_test("tiles and machines",tiles_machines_test); run_test("native login",native_login_test);
        run_test("parity control",parity_control_test);
        std::cout<<(failed_checks?"FAIL: ":"PASS: ")<<failed_checks<<" failed self-test checks"<<std::endl;
        return failed_checks?1:0;
    }
    wire::Items items;
    try {
        if(!options.assets_path.empty()) {
            if(!std::filesystem::is_directory(options.assets_path)) throw std::runtime_error("--assets must be a game asset directory");
            options.assets_path=std::filesystem::canonical(options.assets_path).string();
        }
        items.load(options.items_path,options.assets_path);
        if(items.count<=9640) throw std::runtime_error("Incomplete modern catalog");
        clothing_slots=items.clothing;
        character_state::configure(items.names);
        lock_access::names=items.names;
        progress::configure(items);
        worlds.configure(items);
        side::configure(items);
        if(side::verify_catalog(items.names)) throw std::runtime_error("Side-system item ids do not match the catalog");
        if(families::verify_catalog(items.names)) throw std::runtime_error("Tile-family item ids do not match the catalog");
        if(cooking::verify_catalog(items.names) || spirit_storage::verify_catalog(items.names) || steam::verify_catalog(items.names)) throw std::runtime_error("Cooking or steam item ids do not match the catalog");
        if(tiles_machines::verify_catalog(items.names)) throw std::runtime_error("Machine item ids do not match the catalog");
        if(displays::verify_catalog(items.names)) throw std::runtime_error("Display tile item ids do not match the catalog");
        if(challenge_timer::verify_catalog(items.names)) throw std::runtime_error("Challenge item ids do not match the catalog");
        if(item_effects::verify_catalog(items.names)) throw std::runtime_error("Item effect ids do not match the catalog");
        if(growch::verify_catalog(items.names)) throw std::runtime_error("Growch item ids do not match the catalog");
        gameplay::World::holiday_splice=growch::splice_problem;
        gameplay::World::delay_toggle=faction_warz::delay_toggle;
        gameplay::World::provider_yield=faction_warz::station_yield;
        if(consumable_items::verify_catalog(items.names)) throw std::runtime_error("Consumable item ids do not match the catalog");
        cooking::configure(items);
        log("Catalog v"+std::to_string(items.version)+" records="+std::to_string(items.count)
            +" hash="+std::to_string(items.checksum)+" recipes="+std::to_string(worlds.base.splice_recipes.size())
            +" clothing-mods="+std::to_string(character_state::grants.size())+"/"
            +std::to_string(std::size(playmods::clothing))+" consumables="+std::to_string(consumables::table.size())+"/"
            +std::to_string(std::size(playmods::consumables))+" store="+std::to_string(store::catalogue.size())+"/"
            +std::to_string(std::size(store_data::products)));
        log("Historical rows not offered:"+progress::dropped());
        if(options.check_items) return 0;
        worlds.open(options.data_dir);
        persistence::install(); persistence::load_social(worlds.root);
    } catch(const std::exception& e) { std::cerr<<"Startup failed: "<<e.what()<<"\n"; return 1; }
    std::filesystem::path capture_session;
    if (!options.capture_dir.empty()) {
        try {
            const auto root = std::filesystem::path(options.capture_dir);
            std::filesystem::create_directories(root);
            auto stamp = traffic::timestamp(); std::replace(stamp.begin(), stamp.end(), ':', '-');
            const auto name = "session-"+stamp+"-pid"+std::to_string(platform::process_id());
            for (unsigned suffix = 0; ; ++suffix) {
                capture_session = std::filesystem::absolute(root/(name+(suffix ? "-"+std::to_string(suffix) : "")));
                if (std::filesystem::create_directory(capture_session)) break;
            }
            traffic::capture.open(capture_session/"traffic.jsonl");
            log_file.open(capture_session/"server.log", std::ios::out);
            if (!log_file) throw std::runtime_error("Cannot open session diagnostic log");
        } catch (const std::exception& e) { std::cerr << "Capture startup failed: " << e.what() << '\n'; return 1; }
        traffic::capture.event("session_start", "\"schema_version\":1,\"pid\":"+std::to_string(platform::process_id())
            + ",\"executable\":"+traffic::quote(platform::executable().string())
            + ",\"port\":"+std::to_string(options.port)+",\"http_port\":"+std::to_string(options.http_port)
            + ",\"crc\":"+(options.crc ? "true" : "false")+",\"compression\":"+(options.compression ? "true" : "false")
            + ",\"items_source\":"+traffic::quote(options.items_path)+",\"items_source_version\":"+std::to_string(items.version)
            + ",\"items_wire_version\":"+std::to_string(items.version)+",\"items_wire_checksum\":"+std::to_string(items.checksum)
            + ",\"items_count\":"+std::to_string(items.count)+",\"assets\":"+traffic::quote(options.assets_path)
            + ",\"string_encoding\":\"byte-preserving Latin-1; raw_hex is authoritative\"");
        auto destination = capture_session/"server.log";
        log("=== local diagnostic session; log=" + destination.string() + " ===");
        log("CAPTURE RX/TX application bytes; credential fields are masked in traffic.jsonl; traffic=" + (capture_session/"traffic.jsonl").string());
        log("CAPTURE stop gracefully by creating " + (capture_session/"stop-request").string());
    }
    if (enet_initialize() != 0) { log("ENet initialization failed"); return 1; }
    platform::stop_on_signal(running);
    ENetAddress address{};
    enet_address_set_host(&address, "127.0.0.1");
    address.port = static_cast<enet_uint16>(options.port);
    ENetHost* host = enet_host_create(&address, 64, 2, 0, 0);
    if (!host || !configure(host, options)) {
        log("Cannot create/configure ENet host; UDP port may already be in use.");
        if (host) enet_host_destroy(host);
        enet_deinitialize(); return 1;
    }
    host->maximumPacketSize = wire::max_payload; // Includes large reliable outgoing item transfer.
    log("ENet UDP 127.0.0.1:" + std::to_string(options.port) + " crc=" + (options.crc ? "on" : "off")
        + " compression=" + (options.compression ? "on" : "off"));
    std::thread http;
    if (options.http_port != 0) {
        platform::Socket listener = start_http(options.http_port);
        if (listener == platform::no_socket) {
            log("HTTP bind failed, socket error=" + std::to_string(platform::socket_error())
                + ". Free TCP port or use --http-port 0 if discovery is served elsewhere.");
            enet_host_destroy(host); enet_deinitialize(); return 1;
        }
        http = std::thread(http_loop, listener, options);
        log("HTTP discovery 127.0.0.1:" + std::to_string(options.http_port) + "/growtopia/server_data.php");
    }
    log("Ready for private 5.63 clients. Select TEST or enter a world name. Ctrl+C saves and stops.");
    std::map<ENetPeer*, Session> sessions;
    std::map<ENetPeer*,AppPing> pings;
    auto save_all=[&] {
        worlds.save();
        for(const auto& entry:sessions) player_store::save(worlds.root,entry.second);
        persistence::save_social(worlds.root);
    };
    ENetEvent event{};
    int exit_code = 0;
    try {
    while (running && traffic::capture.ok()) {
        if (!capture_session.empty() && std::filesystem::exists(capture_session/"stop-request")) { log("Capture stop requested."); break; }
        int result = enet_host_service(host, &event, 100);
        if (result < 0) { log("ENet service error"); exit_code = 1; break; }
        if(options.parity_control) parity_control::pump();
        const auto now=gameplay::World::clock_ms();
        // GameWorld::Update @005a0330: unload a world 120 s after its last player left.
        for(auto it=worlds.rooms.begin();it!=worlds.rooms.end();) {
            auto& room=it->second;
            if(!room.players.empty()) { room.empty_since=0; ++it; continue; }
            if(!room.empty_since) room.empty_since=now;
            if(room.parity || it->first=="TEST" || it->first=="BUYWINGS" || now-room.empty_since<120000) { ++it; continue; }
            if(room.dirty) world_store::save(worlds.file(it->first),room.game,room.specials);
            autosave::pacer.written.erase(it->first);
            if(worlds.active==&room) worlds.select("");
            log("WORLD_UNLOAD "+it->first);
            it=worlds.rooms.erase(it);
        }
        for(auto& [name,room]:worlds.rooms) {
            if(room.players.empty()) continue;
            worlds.select(name);
            if(!room.parity) { // a parity scene keeps its trees, fires and weather
                auto growth=room.game.tick(now);
                for(const auto& packet:growth.packets) for(const auto& player:room.players)
                    if(player.first->state==ENET_PEER_STATE_CONNECTED) send_bytes(player.first,packet);
                if(!growth.packets.empty()) room.dirty=true;
                growch::tick_world();
            }
            challenge_timer::tick(now); // before the respawn, which clears the death
            tick_respawns(now);
            playmod_manager::tick(now);
        }
        side::tick(now);
        families::tick(now);
        cooking::tick(now);
        steam::tick(now);
        for(auto& [peer,session]:sessions) {
            if(session.phase!=Phase::world || peer->state!=ENET_PEER_STATE_CONNECTED) continue;
            auto& ping=pings[peer];
            if(now>=ping.next) send_bytes(peer,ping.request(now));
        }
        autosave::tick(autosave::pacer,now,worlds,sessions);
        if (result == 0) continue;
        auto current=sessions.find(event.peer);
        if(current!=sessions.end()) worlds.select(current->second.world_name);
        if (event.type == ENET_EVENT_TYPE_CONNECT) {
            pings.erase(event.peer);
            sessions[event.peer] = Session{};
            sessions[event.peer].id=worlds.allocate_id();
            traffic::capture.connect(event.peer, sessions[event.peer].id, event.data);
            log("CONNECT " + endpoint(event.peer) + " channels=" + std::to_string(event.peer->channelCount)
                + " data=" + std::to_string(event.data));
            if (send_text(event.peer, 1, "")) { enet_host_flush(host); log("TX type=1 channel=0 reliable bytes=5 hello=01 00 00 00 00"); }
            else log("ERROR sending hello");
        } else if (event.type == ENET_EVENT_TYPE_DISCONNECT) {
            log("DISCONNECT " + endpoint(event.peer) + " data=" + std::to_string(event.data));
            pings.erase(event.peer);
            leave_players(event.peer);
            if(auto current=sessions.find(event.peer); current!=sessions.end()) session_rules::forget(current->second);
            if(current!=sessions.end()) {
                player_store::save(worlds.root,current->second);
                online_accounts.erase(current->second.account_id);
                sessions.erase(current);
            }
            traffic::capture.disconnect(event.peer, event.data);
        } else if (event.type == ENET_EVENT_TYPE_RECEIVE) {
            const auto length = event.packet->dataLength;
            const auto found = sessions.find(event.peer);
            const auto rx = traffic::capture.packet("rx", event.peer, event.channelID, event.packet->flags,
                event.packet->data, length, capture_session.empty() || found == sessions.end() ? "{}" : capture_context(found->second));
            traffic::Cause cause(rx);
            std::string prefix = "RX " + endpoint(event.peer) + " channel=" + std::to_string(event.channelID)
                + " bytes=" + std::to_string(length) + " flags=" + std::to_string(event.packet->flags);
            try {
            if(found!=sessions.end() && found->second.phase==Phase::world &&
               (length<5 || event.packet->data[4]!=0)) room().dirty=true;
            if (length < 4 || length>65536) log(prefix + " malformed: application packet outside 4..65536 input bound");
            else {
                uint32_t type = read_u32(event.packet->data);
                log(prefix + " type=" + std::to_string(type));
                if (type == 2 || type == 3) {
                    std::string text(reinterpret_cast<char*>(event.packet->data + 4), length - 4);
                    bool terminated = !text.empty() && text.back() == '\0';
                    if (terminated) text.pop_back();
                    log(std::string("  text trailing-NUL=") + (terminated ? "yes" : "no"));
                    std::vector<std::string> trade_items;
                    auto fields = log_fields(text,trade_items);
                    handle_text(event.peer,sessions.at(event.peer),options,items,type,fields,trade_items);
                } else if(type==4 && length>=60 && event.packet->data[4]==21) {
                    auto ping=pings.find(event.peer);
                    if(ping!=pings.end() && ping->second.receive(event.packet->data,length,now))
                        log("PING reply ms="+std::to_string(ping->second.rtt));
                } else if (type == 4) {
                    handle_update(event.peer,sessions.at(event.peer),event.packet->data,length);
                } else log("UNEXPECTED application type="+std::to_string(type)+" binary body omitted");
            }
            } catch(const std::exception& e) {
                log(std::string("ERROR handling packet: ")+e.what()); enet_peer_disconnect_later(event.peer,0);
            }
            enet_packet_destroy(event.packet);
            if (!capture_session.empty() && found != sessions.end()) traffic::capture.event("request_done", "\"connection_id\":"+std::to_string(found->second.id)
                + ",\"context\":"+capture_context(found->second));
        }
    }
    } catch(const std::exception& e) { log(e.what()); exit_code=1; }
    try { save_all(); } catch(const std::exception& e) { log(e.what()); exit_code=1; }
    running = false;
    if (http.joinable()) http.join();
    enet_host_destroy(host);
    enet_deinitialize();
    if (!traffic::capture.ok()) exit_code = 1;
    log("Stopped.");
    traffic::capture.event("session_end", "\"exit_code\":"+std::to_string(exit_code));
    return exit_code;
}
