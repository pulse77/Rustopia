// SPDX-License-Identifier: MIT
#pragma once
#include <windows.h>
#include <cstdint>
#include <cstddef>

// Recovered Windows layouts, re-verified on 5.62; evidence is in docs/archive/5.59/5.59-exe/networking/.
struct Packet562 {
    std::uint64_t reference_count;
    std::uint32_t flags;
    std::uint32_t padding;
    void* data;
    std::uint64_t length;
    void* free_callback;
    void* user_data;
};
struct Event562 {
    std::uint32_t type;
    std::uint32_t padding0;
    void* peer;
    std::uint8_t channel;
    std::uint8_t padding1[3];
    std::uint32_t data;
    Packet562* packet;
};
static_assert(sizeof(Packet562)==48 && offsetof(Packet562,data)==16 && offsetof(Packet562,length)==24);
static_assert(sizeof(Event562)==32 && offsetof(Event562,channel)==16 && offsetof(Event562,packet)==24);
using Send562 = int (WINAPI*)(void*,std::uint8_t,Packet562*);
using Service562 = int (WINAPI*)(void*,Event562*,std::uint32_t);
using Check562 = int (WINAPI*)(void*,Event562*);
using Destroy562 = void (WINAPI*)(Packet562*);
struct FixtureConfig562 {
    std::uint64_t magic;
    Send562 send;
    Service562 service;
    Check562 check;
    Destroy562 destroy;
};
constexpr std::uint64_t FixtureMagic562 = 0x4754353632544554ULL;
