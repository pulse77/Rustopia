#pragma once
#include <cstdint>
#include <cstring>
#include <string>
#include <vector>
#include <stdexcept>
#include <limits>

// Little-endian update and variant codecs for the private endpoint.
namespace wire {
using Bytes = std::vector<unsigned char>;
constexpr size_t max_payload = 16 * 1024 * 1024;
struct Writer {
    Bytes data;
    size_t limit;
    explicit Writer(size_t bound = max_payload) : limit(bound) {}
    void room(size_t n) const { if (n > limit - data.size()) throw std::runtime_error("serialization limit exceeded"); }
    void u8(uint8_t x) { room(1); data.push_back(x); }
    void u16(uint16_t x) { u8(uint8_t(x)); u8(uint8_t(x >> 8)); }
    void u32(uint32_t x) { for (int i = 0; i < 4; ++i) u8(uint8_t(x >> (i * 8))); }
    void f32(float x) { uint32_t bits; std::memcpy(&bits,&x,4); u32(bits); }
    void raw(const unsigned char* p, size_t n) { room(n); if(n) data.insert(data.end(), p, p+n); }
    void raw(const Bytes& b) { raw(b.data(), b.size()); }
    void str16(const std::string& s) {
        if(s.size() > UINT16_MAX) throw std::runtime_error("string16 too long");
        u16(uint16_t(s.size())); raw(reinterpret_cast<const unsigned char*>(s.data()), s.size());
    }
    void str32(const std::string& s) {
        if(s.size() > 65536) throw std::runtime_error("variant string too long");
        u32(uint32_t(s.size())); raw(reinterpret_cast<const unsigned char*>(s.data()), s.size());
    }
};
struct Reader {
    const unsigned char* data;
    size_t size, pos = 0;
    Reader(const unsigned char* p, size_t n) : data(p), size(n) {}
    explicit Reader(const Bytes& b) : Reader(b.data(), b.size()) {}
    void need(size_t n) const { if(n > size-pos) throw std::runtime_error("truncated binary data at " + std::to_string(pos)); }
    void skip(size_t n) { need(n); pos += n; }
    uint8_t u8() { need(1); return data[pos++]; }
    uint16_t u16() { uint16_t x=u8(); return uint16_t(x | uint16_t(u8()) << 8); }
    uint32_t u32() { uint32_t x=0; for(int i=0;i<4;++i) x |= uint32_t(u8()) << (8*i); return x; }
    std::string text(size_t n) { need(n); std::string s(reinterpret_cast<const char*>(data+pos),n); pos+=n; return s; }
    std::string str16() { auto n=u16(); return text(n); }
    std::string str32() { auto n=u32(); if(n>65536) throw std::runtime_error("variant string limit exceeded"); return text(n); }
    void end() const { if(pos!=size) throw std::runtime_error("unexpected trailing binary data"); }
};
inline float at_float(const unsigned char* p) { float f; std::memcpy(&f,p,4); return f; }
inline uint32_t at32(const unsigned char* p) {
    return uint32_t(p[0]) | uint32_t(p[1])<<8 | uint32_t(p[2])<<16 | uint32_t(p[3])<<24;
}
inline void put32(Bytes& b, size_t p, uint32_t x) {
    if(p>b.size() || b.size()-p<4) throw std::runtime_error("header offset outside packet");
    for(int i=0;i<4;++i) b[p+i]=uint8_t(x>>(i*8));
}
inline void put_float(Bytes& b,size_t p,float x) { uint32_t bits; std::memcpy(&bits,&x,4); put32(b,p,bits); }
struct Variant {
    uint8_t tag;
    std::string text;
    uint32_t number = 0;
    float x=0,y=0,z=0;
    static Variant vec3(float x,float y,float z) {return {4,{},0,x,y,z};}
    static Variant real(float x) { return {1,{},0,x}; }
    static Variant vec2(float x,float y) {return {3,{},0,x,y};}
    static Variant str(const std::string& s) { return {2,s,0}; }
    static Variant uint(uint32_t n) { return {5,{},n}; }
    static Variant sint(int32_t n) { return {9,{},uint32_t(n)}; }
};
inline Bytes variants(const std::vector<Variant>& v) {
    // 5.63 VariantList has seven slots, including the callback name (OnSendToServer uses all).
    if(v.empty() || v.size()>7) throw std::runtime_error("variant list requires 1..7 entries");
    Writer w(65536); w.u8(uint8_t(v.size()));
    for(size_t i=0;i<v.size();++i) {
        w.u8(uint8_t(i)); w.u8(v[i].tag);
        if(v[i].tag==1) w.f32(v[i].x); else if(v[i].tag==2) w.str32(v[i].text);
          else if(v[i].tag==3) {w.f32(v[i].x);w.f32(v[i].y); }
        else if(v[i].tag==4) {w.f32(v[i].x);w.f32(v[i].y);w.f32(v[i].z);}
        else if(v[i].tag==5 || v[i].tag==9) w.u32(v[i].number);
        else throw std::runtime_error("unsupported outbound variant type");
    }
    return w.data;
}
inline std::vector<Variant> parse_variants(const unsigned char* p, size_t n) {
    Reader r(p,n); auto count=r.u8();
    if(!count || count>7) throw std::runtime_error("invalid variant count");
    std::vector<Variant> v(count); unsigned seen=0;
    for(unsigned i=0;i<count;++i) {
        auto index=r.u8(), tag=r.u8();
        if(index>=count || (seen & (1u<<index))) throw std::runtime_error("invalid/duplicate variant index");
        seen |= 1u<<index; v[index].tag=tag;
        if(tag==2) v[index].text=r.str32();
        else if(tag==5 || tag==9) v[index].number=r.u32();
        else if(tag==1) r.skip(4);
        else if(tag==3) r.skip(8);
        else if(tag==4) r.skip(12);
        else if(tag==8) r.skip(16);
        else throw std::runtime_error("unknown variant tag");
    }
    r.end(); return v;
}
inline Bytes update(uint8_t subtype, const Bytes& payload, int32_t netid=-1, int32_t delay=-1) {
    if(payload.size()>max_payload-60) throw std::runtime_error("game update too large");
    Bytes b(60,0); put32(b,0,4); b[4]=subtype;
    put32(b,8,uint32_t(netid)); put32(b,16,payload.empty()?0:8);
    put32(b,24,uint32_t(delay)); put32(b,56,uint32_t(payload.size()));
    b.insert(b.end(),payload.begin(),payload.end()); return b;
}
// Header fields are relative to the full message including its four-byte type.
inline Bytes map_packet(const Bytes& payload,uint32_t clock_ms,bool block_invites=false) {
    auto b=update(4,payload,-1,block_invites?1:0);
    put32(b,48,clock_ms);
    return b;
}
inline Bytes use_door(uint32_t actor,float x,float y,bool teleport) {
    auto b=update(29,{},int32_t(actor),teleport?1:0);
    put_float(b,28,x); put_float(b,32,y);
    return b;
}
inline Bytes inventory_delta(uint16_t item,uint8_t take,uint8_t give) {
    auto b=update(13,{},-1,item);
    b[6]=take; b[7]=give; return b;
}
inline size_t validate_update(const unsigned char* p,size_t n,bool incoming=false) {
    if(n<60 || at32(p)!=4) throw std::runtime_error("missing 56-byte game update header");
    const auto flags=at32(p+16), declared=at32(p+56);
    // The recovered client reader uses minimum lengths, ignores surplus framing
    // bytes, and disregards the length field when the extended flag is absent.
    const auto extended=(incoming && !(flags&8))?0:declared;
    if(extended>max_payload-60 || extended>n-60 || (!(flags&8) && extended))
        throw std::runtime_error("invalid extended payload length/flag");
    const size_t frame=60+size_t(extended);
    if(!incoming && n!=frame) throw std::runtime_error("unexpected update trailing bytes");
    return frame;
}
inline uint32_t hash(const Bytes& b) {
    uint32_t x=0x55555555;
    for(auto c:b) x=(x<<5 | x>>27)+c;
    return x;
}
inline Bytes inventory() {
    Writer w(32); w.u8(1); w.u32(100); w.u16(2);
    for(uint16_t id:{uint16_t(18),uint16_t(32)}) { w.u16(id); w.u8(1); w.u8(0); }
    return w.data;
}
} // namespace wire
