// SPDX-License-Identifier: MIT
#pragma once
namespace machines {
// Words the client is never sent: DNA Processor strands; Howler {seconds, speed, disabled}.
// Saved in the world file behind tag 'M' (persistence.hpp).
using Words=std::vector<uint32_t>;
inline std::map<std::string,std::map<unsigned,Words>> store;
inline Words* words(unsigned index) {
    const auto w=store.find(travel::world());
    if(w==store.end()) return nullptr;
    const auto t=w->second.find(index);
    return t==w->second.end()?nullptr:&t->second;
}
inline void keep(unsigned index,Words v) { store[travel::world()][index]=std::move(v); room().dirty=true; }
} // namespace machines
