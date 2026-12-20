// SPDX-License-Identifier: MIT
#pragma once

// Packet-relative offsets below include the four-byte ENet application type.
// Receiver evidence and the origin of the neutral movement values are in
// ../state-evidence.md. Only explicit session grants change ability bits.
namespace character_state {
constexpr uint32_t double_jump = 2;

template<class Emit>
inline void emit(const Session& actor, Emit output) {
    auto state = wire::update(20, {}, int32_t(actor.id), int32_t(actor.character_flags));
    state[6] = state[7] = 128;             // neutral build and punch reach
    wire::put32(state, 12, 0xff);          // pupil color
    wire::put_float(state, 20, 125.f);     // swim limit
    wire::put_float(state, 28, 1200.f);    // acceleration
    wire::put_float(state, 32, 200.f);     // knockback
    wire::put_float(state, 36, 250.f);     // horizontal speed limit
    wire::put_float(state, 40, 1000.f);    // gravity
    wire::put32(state, 52, UINT32_MAX);    // eye color
    output(state);
    // 5.63 0x140521790 clears jump grants. Only reapply active grants, and
    // always after the reset, on the same ordered channel.
    if(actor.jump_mods)
        output(wire::update(45, {actor.jump_mods}, int32_t(actor.id), 0));
}

inline void send(ENetPeer* peer, const Session& actor) {
    emit(actor, [peer](const wire::Bytes& bytes) { send_bytes(peer, bytes); });
}
}
