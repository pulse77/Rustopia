// SPDX-License-Identifier: MIT
#pragma once
#include <windows.h>
#include <cstdint>
#include <cstddef>

// Recovered Windows 5.59 layouts; evidence is in docs/5.59-exe/networking/.
struct Packet559 {
    std::uint64_t reference_count;
    std::uint32_t flags;
    std::uint32_t padding;
    void* data;
    std::uint64_t length;
    void* free_callback;
    void* user_data;
};
struct Event559 {
    std::uint32_t type;
    std::uint32_t padding0;
    void* peer;
    std::uint8_t channel;
    std::uint8_t padding1[3];
    std::uint32_t data;
    Packet559* packet;
};
static_assert(sizeof(Packet559)==48 && offsetof(Packet559,data)==16 && offsetof(Packet559,length)==24);
static_assert(sizeof(Event559)==32 && offsetof(Event559,channel)==16 && offsetof(Event559,packet)==24);
using Send559 = int (WINAPI*)(void*,std::uint8_t,Packet559*);
using Service559 = int (WINAPI*)(void*,Event559*,std::uint32_t);
using Check559 = int (WINAPI*)(void*,Event559*);
using Destroy559 = void (WINAPI*)(Packet559*);
struct FixtureConfig559 {
    std::uint64_t magic;
    Send559 send;
    Service559 service;
    Check559 check;
    Destroy559 destroy;
};
constexpr std::uint64_t FixtureMagic559 = 0x4754353539544554ULL;
