#define WIN32_LEAN_AND_MEAN
#include <winsock2.h>
#include <windows.h>
#include <enet/enet.h>
#include <chrono>
#include <iostream>
#include "traffic_log.hpp"

int main(int argc, char** argv) {
    if (argc != 2 || enet_initialize() != 0) return 1;
    auto host = enet_host_create(nullptr, 1, 2, 0, 0);
    if (!host) return 1;
    host->checksum = enet_crc32;
    if (enet_host_compress_with_range_coder(host)) return 1;
    ENetAddress address{}; enet_address_set_host(&address, "127.0.0.1");
    address.port = static_cast<enet_uint16>(std::stoi(argv[1]));
    auto peer = enet_host_connect(host, &address, 2, 0);
    bool sent = false;
    auto deadline = std::chrono::steady_clock::now()+std::chrono::seconds(5);
    ENetEvent event{};
    while (peer && std::chrono::steady_clock::now() < deadline) {
        const auto status = enet_host_service(host, &event, 50);
        if (status < 0) break;
        if (!status) continue;
        if (event.type == ENET_EVENT_TYPE_RECEIVE) {
            const bool hello = event.packet->dataLength == 5 && wire::at32(event.packet->data) == 1;
            enet_packet_destroy(event.packet);
            if (!hello || sent) continue;
            auto send_packet = [&](const wire::Bytes& bytes) {
                auto packet = enet_packet_create(bytes.data(), bytes.size(), ENET_PACKET_FLAG_RELIABLE);
                if (!packet || enet_peer_send(peer, 0, packet)) throw std::runtime_error("probe send failed");
                std::cout << "HEX " << traffic::hex(bytes.data(), bytes.size()) << '\n';
            };
            const std::string text = "action|dialog_return\ndialog_name|fixture\nrepeat|one\nrepeat|two\n|text|probe \xc3\xa9\npassword|capture-test-only\nstandalone\n";
            wire::Writer w; w.u32(3); w.raw(reinterpret_cast<const unsigned char*>(text.data()), text.size()); w.u8(0);
            send_packet(w.data);
            auto unknown = wire::Bytes{9,3,0,0,0,255,128,13,10}; send_packet(unknown);
            auto header = wire::update(99,{},-42,123);
            header[5] = 200; header[6] = 201; header[7] = 202;
            wire::put32(header,12,0x12345678); wire::put32(header,16,0x80000004);
            wire::put_float(header,20,1.25f); wire::put_float(header,28,12.5f); wire::put_float(header,32,-30.25f);
            wire::put_float(header,36,4.5f); wire::put32(header,40,0x7fc00001);
            wire::put_float(header,44,-2.0f); wire::put32(header,48,uint32_t(-7)); wire::put32(header,52,88);
            wire::put32(header,56,999); header.insert(header.end(),{0xde,0xad,0xbe,0xef}); send_packet(header);
            auto callback = wire::update(1,wire::variants({wire::Variant::str("CaptureFixture"),wire::Variant::vec2(1.5f,-2.25f),wire::Variant::sint(-5)}));
            send_packet(callback);
            // Unsupported variant tags must preserve raw bytes and produce valid JSON.
            send_packet(wire::update(1,{1,0,255}));
            wire::Bytes oversized(65540,0xab); wire::put32(oversized,0,777); send_packet(oversized);
            send_packet({1,2,3});
            send_packet({4,0,0,0,99});
            enet_host_flush(host); sent = true;
        }
        if (event.type == ENET_EVENT_TYPE_DISCONNECT) break;
    }
    enet_host_destroy(host); enet_deinitialize();
    return sent ? 0 : 1;
}
