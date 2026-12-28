#pragma once
#include <atomic>
#include <chrono>
#include <cmath>
#include <filesystem>
#include <fstream>
#include <iomanip>
#include <map>
#include <mutex>
#include <sstream>
#include <string>
#include <iostream>
#include <stdexcept>
#include <enet/enet.h>
#include "platform.hpp"
#include "protocol.hpp"

// JSON strings map bytes to Latin-1 code points. raw_hex is the wire authority.
namespace traffic {
inline std::string quote(const std::string& value) {
    std::ostringstream out;
    out << '"';
    for (unsigned char c : value) {
        if (c == '"' || c == '\\') out << '\\' << char(c);
        else if (c >= 32 && c < 127) out << char(c);
        else out << "\\u00" << std::hex << std::setfill('0') << std::setw(2) << unsigned(c);
    }
    out << '"';
    return out.str();
}
inline std::string hex(const unsigned char* p, size_t n) {
    static const char digits[] = "0123456789abcdef";
    std::string out(n * 2, '0');
    for (size_t i = 0; i < n; ++i) {
        out[2*i] = digits[p[i] >> 4]; out[2*i+1] = digits[p[i] & 15];
    }
    return out;
}
inline std::string timestamp() {
    const auto [t,ms]=platform::now(true);
    std::ostringstream out;
    out << std::setfill('0') << std::setw(4) << t.tm_year+1900 << '-' << std::setw(2) << t.tm_mon+1
        << '-' << std::setw(2) << t.tm_mday << 'T' << std::setw(2) << t.tm_hour << ':'
        << std::setw(2) << t.tm_min << ':' << std::setw(2) << t.tm_sec << '.'
        << std::setw(3) << ms << 'Z';
    return out.str();
}
inline std::string number(float value) {
    if (!std::isfinite(value)) return "null";
    std::ostringstream out; out << std::setprecision(9) << value; return out.str();
}
inline float float_at(const unsigned char* p) {
    auto bits = wire::at32(p); float value; std::memcpy(&value, &bits, 4); return value;
}
inline std::string text_decode(const unsigned char* p, size_t n) {
    std::string text(reinterpret_cast<const char*>(p), n);
    const bool terminated = !text.empty() && text.back() == '\0';
    if (terminated) text.pop_back();
    std::ostringstream out;
    out << "\"text\":" << quote(text) << ",\"trailing_nul\":" << (terminated ? "true" : "false")
        << ",\"lines\":[";
    size_t start = 0; bool comma = false;
    while (start < text.size()) {
        auto end = text.find('\n', start);
        if (end == std::string::npos) end = text.size();
        const auto line = text.substr(start, end-start);
        if (comma) out << ',';
        comma = true;
        out << "{\"raw\":" << quote(line);
        auto split = line.find('|');
        if (split != std::string::npos) {
            out << ",\"key\":" << quote(line.substr(0, split))
                << ",\"value\":" << quote(line.substr(split+1));
        }
        out << '}'; start = end+1;
    }
    out << ']'; return out.str();
}
inline std::string variant_decode(const unsigned char* p, size_t n) {
    wire::Reader r(p, n); const auto count = r.u8();
    if (!count || count > 6) throw std::runtime_error("invalid variant count");
    std::ostringstream out; out << '['; unsigned seen = 0;
    for (unsigned i = 0; i < count; ++i) {
        if (i) out << ',';
        const auto index = r.u8(), tag = r.u8();
        if (index >= count || (seen & (1u << index))) throw std::runtime_error("invalid/duplicate variant index");
        seen |= 1u << index;
        out << "{\"index\":" << unsigned(index) << ",\"tag\":" << unsigned(tag);
        if (tag == 2) out << ",\"value\":" << quote(r.str32());
        else if (tag == 5 || tag == 9) {
            const auto bits = r.u32();
            out << ",\"u32\":" << bits << ",\"i32\":" << int32_t(bits);
        } else if (tag == 1 || tag == 3 || tag == 4 || tag == 8) {
            const size_t values = tag == 1 ? 1 : tag == 3 ? 2 : tag == 4 ? 3 : 4;
            out << ",\"values\":[";
            for (size_t j = 0; j < values; ++j) {
                if (j) out << ',';
                const auto bits = r.u32(); float value; std::memcpy(&value, &bits, 4);
                out << "{\"bits\":" << bits << ",\"float\":" << number(value) << '}';
            }
            out << ']';
        } else throw std::runtime_error("unsupported variant tag=" + std::to_string(tag));
        out << '}';
    }
    r.end(); out << ']'; return out.str();
}
inline std::string packet_decode(const unsigned char* p, size_t n) {
    std::ostringstream out;
    if (n < 4) return "\"decode_error\":\"application header shorter than four bytes\"";
    const auto type = wire::at32(p);
    out << "\"application_type\":" << type;
    if (type == 2 || type == 3 || type == 5 || type == 6)
        out << ',' << text_decode(p+4, n-4);
    if (type != 4) return out.str();
    if (n < 60) return out.str() + ",\"decode_error\":\"game update header shorter than 56 bytes\"";
    out << ",\"update\":{\"subtype\":" << unsigned(p[4])
        << ",\"byte5\":" << unsigned(p[5]) << ",\"byte6\":" << unsigned(p[6])
        << ",\"byte7\":" << unsigned(p[7]);
    // Absolute packet offsets, including the four-byte application envelope.
    out << ",\"words\":[";
    for (size_t offset = 8; offset <= 56; offset += 4) {
        if (offset != 8) out << ',';
        const auto bits = wire::at32(p+offset);
        out << "{\"offset\":" << offset << ",\"u32\":" << bits
            << ",\"i32\":" << int32_t(bits) << ",\"float\":" << number(float_at(p+offset)) << '}';
    }
    const auto flags = wire::at32(p+16), declared = wire::at32(p+56);
    out << "],\"net_id\":" << int32_t(wire::at32(p+8))
        << ",\"secondary_id\":" << int32_t(wire::at32(p+12))
        << ",\"flags\":" << flags << ",\"data_u32\":" << wire::at32(p+24)
        << ",\"position\":[" << number(float_at(p+28)) << ',' << number(float_at(p+32))
        << "],\"velocity\":[" << number(float_at(p+36)) << ',' << number(float_at(p+40))
        << "],\"tile\":[" << int32_t(wire::at32(p+48)) << ',' << int32_t(wire::at32(p+52))
        << "],\"declared_extended_size\":" << declared << ",\"bytes_after_header\":" << n-60;
    try {
        const auto frame = wire::validate_update(p, n, true);
        out << ",\"frame_size\":" << frame << ",\"trailer_size\":" << n-frame;
        if (p[4] == 1 && frame > 60) {
            // Build separately so unsupported tags cannot leave half-written JSON.
            const auto variants = variant_decode(p+60, frame-60);
            out << ",\"variants\":" << variants;
        }
    } catch (const std::exception& e) { out << ",\"decode_error\":" << quote(e.what()); }
    out << '}'; return out.str();
}

inline bool credential_key(std::string key) {
    for(char& c:key) c=char(std::tolower(static_cast<unsigned char>(c)));
    return key=="wk" || key=="mac" || key=="rid" || key=="gid" || key=="meta" || key=="tankidname" || key=="tankidpass" || key=="logon"
        || key=="password" || key=="verify" || key=="growid"
        || key=="ltoken" || key=="token" || key=="uuidtoken" || key=="username";
}
// Traffic capture remains useful for packet shape while replacing account
// identifiers/passwords with same-length masks in raw_hex and decoded text.
inline std::vector<unsigned char> redact_credentials(const unsigned char* p,size_t n) {
    std::vector<unsigned char> out(p,p+n);
    if(n<4) return out;
    const auto type=wire::at32(out.data());
    if(type==2 || type==3) {
        size_t start=4;
        while(start<n) {
            size_t end=start;
            while(end<n && out[end]!='\n' && out[end]!='\0') ++end;
            const auto split=std::find(out.begin()+start,out.begin()+end,'|');
            if(split!=out.begin()+end) {
                const std::string key(out.begin()+start,split);
                if(credential_key(key))
                    std::fill(split+1,out.begin()+end,static_cast<unsigned char>('*'));
            }
            start=end+1;
        }
    } else if(type==4 && n>=60 && out[4]==1) {
        try {
            const auto frame=wire::validate_update(out.data(),out.size(),true);
            if(frame>60) {
                auto values=wire::parse_variants(out.data()+60,frame-60);
                if(!values.empty() && values[0].tag==2 && values[0].text=="SetHasGrowID") {
                    for(size_t i:{size_t(2),size_t(3)}) if(i<values.size() && values[i].tag==2)
                        std::fill(values[i].text.begin(),values[i].text.end(),'*');
                    const auto encoded=wire::variants(values);
                    if(encoded.size()==frame-60)
                        std::copy(encoded.begin(),encoded.end(),out.begin()+60);
                }
            }
        } catch(const std::exception&) { /* Keep malformed packet bytes for diagnosis. */ }
    }
    return out;
}

inline thread_local uint64_t cause = 0;
struct Cause {
    uint64_t previous;
    explicit Cause(uint64_t value) : previous(cause) { cause = value; }
    ~Cause() { cause = previous; }
};
class Recorder {
    std::mutex mutex;
    std::ofstream file;
    std::map<ENetPeer*, uint32_t> connections;
    std::chrono::steady_clock::time_point start = std::chrono::steady_clock::now();
    uint64_t sequence = 0;
    std::atomic<bool> failed{false};
    uint64_t write_locked(const std::string& fields) {
        if (!file.is_open() || failed) return 0;
        const auto seq = ++sequence;
        const auto us = std::chrono::duration_cast<std::chrono::microseconds>(std::chrono::steady_clock::now()-start).count();
        file << "{\"seq\":" << seq << ",\"utc\":" << quote(timestamp()) << ",\"elapsed_us\":" << us
             << ",\"cause_rx\":" << cause << ',' << fields << "}\n";
        file.flush();
        if (!file && !failed.exchange(true)) std::cerr << "TRAFFIC CAPTURE WRITE FAILED; stopping server to avoid silent capture gaps.\n";
        return seq;
    }
    std::string peer_fields(ENetPeer* peer) {
        char ip[64] = {}; enet_address_get_host_ip(&peer->address, ip, sizeof(ip));
        const auto found = connections.find(peer);
        return "\"connection_id\":" + std::to_string(found == connections.end() ? 0 : found->second)
            + ",\"endpoint\":" + quote(std::string(ip)+":"+std::to_string(peer->address.port));
    }
public:
    void open(const std::filesystem::path& path) {
        file.open(path, std::ios::binary | std::ios::trunc);
        if (!file) throw std::runtime_error("Cannot open traffic capture: " + path.string());
        start = std::chrono::steady_clock::now();
    }
    bool ok() const { return !failed; }
    uint64_t event(const std::string& kind, const std::string& fields) {
        std::lock_guard<std::mutex> lock(mutex);
        return write_locked("\"event\":" + quote(kind) + (fields.empty() ? "" : ","+fields));
    }
    void note(const std::string& text) { event("diagnostic", "\"message\":" + quote(text)); }
    void connect(ENetPeer* peer, uint32_t id, uint32_t data) {
        std::lock_guard<std::mutex> lock(mutex); connections[peer] = id;
        write_locked("\"event\":\"connect\"," + peer_fields(peer) + ",\"data\":" + std::to_string(data)
            + ",\"channels\":" + std::to_string(peer->channelCount));
    }
    void disconnect(ENetPeer* peer, uint32_t data) {
        std::lock_guard<std::mutex> lock(mutex);
        write_locked("\"event\":\"disconnect\"," + peer_fields(peer) + ",\"data\":" + std::to_string(data));
        connections.erase(peer);
    }
    uint64_t packet(const char* direction, ENetPeer* peer, unsigned channel, uint32_t flags,
                    const unsigned char* p, size_t n, const std::string& context = "") {
        if(!file.is_open()) return 0;
        const auto safe = redact_credentials(p,n);
        const auto decoded = packet_decode(safe.data(), safe.size());
        const auto raw = hex(safe.data(), safe.size());
        std::lock_guard<std::mutex> lock(mutex);
        return write_locked("\"event\":\"packet\",\"direction\":" + quote(direction) + ',' + peer_fields(peer)
            + ",\"channel\":" + std::to_string(channel) + ",\"enet_flags\":" + std::to_string(flags)
            + ",\"size\":" + std::to_string(n) + ",\"raw_hex\":" + quote(raw)
            + (context.empty() ? "" : ",\"context\":"+context) + ',' + decoded);
    }
};
inline Recorder capture;
} // namespace traffic
