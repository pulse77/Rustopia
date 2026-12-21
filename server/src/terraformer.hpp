// SPDX-License-Identifier: MIT
#pragma once
// Terraformer world types (Terraformer::TerraformAsType @006db710) of the historical
// Linux server build, ported for the default 100x60 world (params 0,0) only.
// Item ids are commented with their names from the build's item_definitions.txt.
//
// RNG: Random(n) @0049e530 is rand()%n (0 without a rand() call when n==0) and
// RandomRange(a,b) @0049e550 is a+rand()%(b-a) (a when a==b), i.e. [a,b). They map
// to World::random / World::random_range. The reference rand() call order is kept.
// One difference: for b<a the reference still calls rand() and C's % keeps the
// sign of rand(), giving [a, 2a-b); detail::Gen::rr reproduces that.
// Tile indices are raw y*100+x like the reference's pointer arithmetic (a column
// past the edge wraps into the next row); indices outside the map are ignored [I].
// Tags: [I] inferred, [U] uncertain, [omitted] not representable in World.
// Tile extras that Tile::Set @007909f0 creates for some item types (chests,
// gateways, switcheroos, treasures, boomboxes) are [omitted]; the main door's
// "EXIT" label is written by World::write_tile.
#include <algorithm>
#include <cmath>
#include <vector>

namespace terraformer {
enum Type { standard=0, beach=1, desert=2, harvest=3, mars=4, empty=5, undersea=6, cave=7, jungle=8 };

namespace detail {
constexpr int W=100, H=60;
constexpr uint16_t water=gameplay::World::water; // tile flag 0x400

struct Gen {
    gameplay::World& w;
    // World::Clear @0073c2f0: empties the map and objects and zeroes the weather (+0x74).
    void clear() {
        std::fill(w.foreground.begin(),w.foreground.end(),0);
        std::fill(w.background.begin(),w.background.end(),0);
        w.fixture_tiles.clear(); w.trees.clear(); w.damage.clear(); w.drops.clear();
        w.provider_tiles.clear(); w.timed_tiles.clear();
        w.weather=0;
    }
    static bool in(int x,int y) { return x>=0 && y>=0 && x<W && y<H; }
    static long at(int x,int y) { return long(y)*W+x; }
    static bool ok(long i) { return i>=0 && i<long(W)*H; }
    uint16_t fg(int x,int y) const { const long i=at(x,y); return ok(i)?w.foreground[size_t(i)]:0; }
    uint16_t bg(int x,int y) const { const long i=at(x,y); return ok(i)?w.background[size_t(i)]:0; }
    uint16_t flags(long i) const {
        const auto t=w.fixture_tiles.find(size_t(i));
        return t==w.fixture_tiles.end()?0:t->second.flags;
    }
    // Generated tiles never carry a lock parent or stored extra, only flags.
    void put_flags(long i,uint16_t f) {
        if(f) w.fixture_tiles[size_t(i)].flags=f; else w.fixture_tiles.erase(size_t(i));
    }
    // Tile::SetFlag @007903d0.
    void flag(int x,int y,uint16_t f) { const long i=at(x,y); if(ok(i)) put_flags(i,uint16_t(flags(i)|f)); }
    bool wet(int x,int y) const { const long i=at(x,y); return ok(i) && (flags(i)&water); }
    // Tile::Set(id,0,world,false) @007909f0: item 0 clears flags 0x2c4, the main door
    // clears 0xe000, and the extra-data bit 0x1 is always cleared.
    void set(int x,int y,uint16_t id) {
        const long i=at(x,y); if(!ok(i)) return;
        uint16_t f=flags(i);
        if(id==0) f&=0xfd3b;
        if(id==6) f&=0x1fff;
        put_flags(i,uint16_t(f&0xfffe));
        w.foreground[size_t(i)]=id; w.trees.erase(size_t(i));
    }
    // Tile::SetBG @0078d4b0: background 0 clears flag 0x100.
    void set_bg(int x,int y,uint16_t id) {
        const long i=at(x,y); if(!ok(i)) return;
        if(id==0) put_flags(i,uint16_t(flags(i)&0xfeff));
        w.background[size_t(i)]=id;
    }
    // WorldTileMap::SetTile @0073e400 bounds-checks, then routes by item type; every
    // item passed here is a foreground type, so it reduces to Tile::Set.
    void set_tile(int x,int y,uint16_t id) { if(in(x,y)) set(x,y,id); }
    int rr(int a,int b) {
        if(a==b) return a;
        if(a<b) return w.random_range(a,b);
        return a+w.random(a-b); // b<a: rand()%(negative) is non-negative in C
    }
    int rnd(int n) { return n>0?w.random(n):0; }
    // WorldTileMap::FillRect @0073df00: rect [l,r)x[t,b); only left/top are clamped;
    // -1 (0xffffffff) leaves that layer unchanged.
    void fill_rect(int l,int t,int r,int b,int f,int bgid) {
        if(t<0) t=0;
        if(l<0) l=0;
        if(f<0 && bgid<0) return;
        for(int x=l;x<r;++x) for(int y=t;y<b;++y) {
            if(f>=0) set(x,y,uint16_t(f));
            if(bgid>=0) set_bg(x,y,uint16_t(bgid));
        }
    }
    // WorldTileMap::FillRectRandom @0073e090: n picks, x before y, even when both
    // layers are -1.
    void fill_rect_random(int l,int t,int r,int b,int f,int bgid,int n) {
        for(;n>0;--n) {
            const int x=rr(l,r), y=rr(t,b);
            if(f>=0) set(x,y,uint16_t(f));
            if(bgid>=0) set_bg(x,y,uint16_t(bgid));
        }
    }
    // WorldObjectMap::InsertItem @007cb9f0 at Tile::GetCenterInWorldCoordinates
    // @0078dc30 (x*32+16) minus 8.
    void drop(int x,int y,uint16_t item,uint8_t count) {
        if(!item) return; // [I] see summer_item
        gameplay::Drop d{++w.last_uid,float(x*32+8),float(y*32+8),item,count};
        w.drops.emplace(d.uid,d);
    }
    // Main door (6, Main Door) with bedrock (8, Bedrock) on the tile below it.
    void door(int x,int y) { set(x,y,6); set(x,y+1,8); }
};

// Terraformer::Coral @006d40c0 (constprop of Coral @006d4570, first excluded
// direction 1): random walk of 832 (Coral) through empty water tiles.
inline void coral(Gen& g,int x,int y) {
    if(!Gen::in(x,y) || !g.wet(x,y)) return;
    int back=1;
    while(g.fg(x,y)==0) {
        g.set_tile(x,y,832); // Coral
        int r;
        do r=g.rr(0,4); while(r==back);
        switch(r) {
            case 0: ++x; back=2; break;
            case 1: ++y; back=3; break;
            case 2: --x; back=0; break;
            default: --y; back=1; break;
        }
        if(!Gen::in(x,y) || !g.wet(x,y)) return;
    }
}

// Summer_Item @005ee8f0: CWeightRand::GetRandom @004aab80 over these weights. It
// draws one rand(), scales by 1/2^31 (_DAT_0092b848) and returns the first id, in
// id order, whose cumulative float odds exceed it.
inline uint16_t summer_item(Gen& g) {
    struct Choice { uint16_t id; int weight; };
    static const Choice table[]={
        {442,1800},  // Sand
        {822,1000},  // Water Bucket
        {832,1000},  // Coral
        {834,1000},  // Fireworks
        {838,1000},  // Women's Swimsuit
        {840,1000},  // Men's Swimsuit
        {842,200},   // Hula Bobblehead
        {844,200},   // Swim Fins
        {846,1000},  // Seaweed
        {848,500},   // Beach Umbrella
        {850,1000},  // Ocean Rock
        {1680,100},  // Super Fireworks
        {2856,1200}, // Sun Block
        {2858,800},  // Tiki Torch
        {2860,800},  // Cow Skull
        {2862,600},  // Flamingo
        {3698,300},  // Red Flip Flops
        {3700,300},  // Green Flip Flops
        {3702,300},  // Blue Flip Flops
        {3704,600},  // Paper Airplane
        {3740,600},  // Root Beer
        {3742,600},  // Spray Tan
        {4804,1000}, // Silk Bolt - Floral
        {4810,300},  // Floral Lei
        {4812,300},  // Zinc
    };
    long sum=0;
    for(const auto& c:table) sum+=c.weight;
    const float total=float(sum);
    // [I] rand() stand-in: World::rng in [0,2^31-1).
    const float r=float(g.rnd(0x7fffffff))*4.656612873077393e-10f;
    float cum=0.0f;
    for(const auto& c:table) { cum+=float(c.weight)/total; if(r<cum) return c.id; }
    return 0; // reference falls back to index 0; drop() then skips it [I]
}
} // namespace detail

// Terraformer::MakeBeach @006d4660. Weather 1.
inline void make_beach(gameplay::World& world) {
    using namespace detail;
    Gen g{world}; g.clear();
    constexpr int bottom=54, door_span=25; // local_7c, local_78
    const int surface=int(float(H)*0.4f);  // _DAT_0094291c = 0.4f -> 24
    const bool right=g.rr(0,2)==0;         // sea on the left, beach on the right
    int col=right?W-1:0;
    g.fill_rect(col,surface,col+1,bottom,442,850); // Sand, Ocean Rock
    int depth=surface;
    for(int k=0;;) {
        col=right?col-1:col+1;
        if(k>door_span && g.rr(0,4)==0) depth+=depth<bottom;
        if(k+1>=W) break; // the final rand() above still happens
        ++k;
        g.fill_rect(col,depth,col+1,bottom,442,850); // Sand, Ocean Rock
        for(int y=surface;y<depth;++y) {
            g.flag(col,y,water);
            const long i=Gen::at(col,y);
            if(Gen::ok(i)) world.background[size_t(i)]=850; // Ocean Rock, raw store
        }
    }
    // 6 coral walks, each from the last water tile above the sea floor.
    for(int left=6;left;--left) for(int tries=100;tries;--tries) {
        const int x=g.rr(0,W);
        bool seen=false, hit=false;
        for(int y=surface;y<H;++y) {
            if(!seen) { seen=g.wet(x,y); continue; }
            if(g.fg(x,y)) { coral(g,x,y-1); hit=true; break; }
        }
        if(hit) break;
    }
    // 15 seaweed: above the first coral, or above sand/coral once in water.
    for(int left=15;left;--left) for(int tries=100;tries;--tries) {
        const int x=g.rr(0,W);
        bool seen=false, hit=false;
        for(int y=surface;y<H && !hit;++y) {
            const uint16_t f=g.fg(x,y);
            if(!seen) { if(f==832) hit=true; else seen=g.wet(x,y); }
            else if(f==442 || f==832) hit=true;
            if(hit) g.set_tile(x,y-1,846); // Seaweed
        }
        if(hit) break;
    }
    // Buried chests with a Summer_Item drop; after the first chest that rolls
    // RandomRange(0,3)!=0, every later pick becomes a rock instead.
    const int chests=g.rr(3,20);
    bool rocks=false;
    for(int i=0;i<chests;++i) for(int tries=100;tries;--tries) {
        const int x=g.rr(0,W), y=g.rr(surface+1,H-5);
        if(g.fg(x,y)!=442) continue; // Sand
        if(rocks) g.set_tile(x,y,10); // Rock
        else {
            rocks=g.rr(0,3)!=0;
            g.set_tile(x,y,596); // Treasure Chest
            g.drop(x,y,summer_item(g),1);
        }
        break;
    }
    g.fill_rect(0,bottom,W,H,8,-1); // Bedrock
    int door=g.rr(0,door_span);
    if(right) door=W-1-door;
    g.door(door,surface-1);
    auto on_sand=[&](int x) { return g.fg(x,surface)==442 && g.fg(x,surface-1)==0; };
    const int palms=g.rr(1,7);
    for(int i=0;i<palms;++i) for(int tries=100;tries;--tries) {
        const int x=g.rr(0,W);
        if(!on_sand(x)) continue;
        g.set_tile(x,surface-1,854); // Palm Tree
        if(g.rnd(2)==0) g.flag(x,surface-1,0x20); // flipped
        break;
    }
    for(int tries=100;tries;--tries) {
        const int x=g.rr(0,W);
        if(!on_sand(x)) continue;
        g.set_tile(x,surface-1,848); // Beach Umbrella
        if(g.rnd(2)==0) g.flag(x,surface-1,0x20);
        break;
    }
    world.weather=1;
}

// Terraformer::MakeDesert @006d4eb0: sand, then a step pyramid of rooms. Weather 3.
inline void make_desert(gameplay::World& world) {
    using namespace detail;
    Gen g{world}; g.clear();
    constexpr int bottom=54, door_span=25;
    const int ground=int(float(H)*0.6f); // _DAT_00966658 = 0.6f -> 36
    const bool right=g.rr(0,2)==0;
    g.fill_rect(0,ground,W,H,442,14);                // Sand, Cave Background
    g.fill_rect_random(1,ground+1,W-1,bottom,944,-1,50); // Boulder
    g.fill_rect(0,bottom,W,H,8,-1);                  // Bedrock
    g.fill_rect_random(1,H-10,W-1,H-8,4,-1,30);      // Lava
    g.fill_rect_random(1,H-8,W-1,bottom,4,-1,130);   // Lava
    const int cacti=g.rr(3,20);
    g.fill_rect_random(0,ground-1,W,ground,330,-1,cacti); // Cactus
    int door=g.rr(0,door_span);
    if(right) door=W-1-door;
    g.door(door,ground-1);
    const int u=g.rr(W/6,W>>1);
    int width=u-((u&1)==0); // odd base width
    const int left=right?g.rr(0,door-1-width):g.rr(door+1,W-width-1);
    int half=width/2, apex=half+1;
    if(ground-1<=apex) { width=ground*2-5; half=width/2; apex=half+1; }
    const int peak=half+left, end=width+left;
    for(int x=left,height=1;x<end;++x) {
        g.fill_rect(x,ground-height,x+1,ground,332,434); // Sandstone, Sandstone Wall
        if((x==left && !right) || (x==end-1 && right)) { // entrance facing the door
            g.set(x,ground-1,0); g.set_bg(x,ground-1,0);
        }
        height+=x>=peak?-1:1;
    }
    const int top=ground-apex+1;
    int y=top;
    while(y<ground) {
        int rows=g.rr(1,5);
        const int v=width+(y+rows-ground)*2;
        int lo,hi,wmin,wmax;
        if(v<2) { lo=-1; hi=1; wmax=3; wmin=2; }
        else { wmin=v>>2; hi=v>>1; wmax=v+1; lo=-(v/2); if(wmin<2) wmin=2; }
        const int room_w=g.rr(wmin,wmax);
        int room_x=g.rr(peak+lo,peak+hi-room_w);
        if(ground<=y+rows) room_x=right?end-room_w:left;
        int next=y;
        for(int row=y;rows>0;) {
            next=row+1;
            const int r3=g.rnd(3);
            bool spikes=false, obelisk=rows==1;
            if(rows==1 && y<row-1 && next<ground-1 && g.rnd(5)==0) { spikes=true; obelisk=false; }
            for(int x=room_x;x<room_x+room_w;++x) if(g.bg(x,row-1) && g.bg(x,row)) {
                g.set(x,row,spikes?162:0); // Death Spikes or air
                if(r3==0) g.set_bg(x,row,436); // Wall Like An Egyptian
            }
            if(obelisk) for(int t=20;t;--t) {
                const int x=g.rr(0,room_w)+room_x;
                if(g.bg(x,row) && !g.fg(x,row)) { g.set(x,row,974); break; } // Obelisk
            }
            if(next>=ground || --rows==0) break;
            row=next;
        }
        // Two-wide shafts up from the room floor, with Wooden Platforms (102)
        // alternating sides every third row.
        const int q=room_w/4;
        int cap=2;
        if(q>0) cap=q>3?4:q+1;
        const int shafts=g.rr(1,cap);
        for(int i=0;i<shafts;++i) {
            const int hx=g.rr(room_x,room_w-1+room_x);
            bool side=g.rnd(2)==0;
            if(next-1<=1 || !g.bg(hx,next-2)) continue;
            int cur=next-1, above=next-2, step=1;
            for(;;) {
                if(cur<y && !g.fg(hx,cur)) break;
                if(step==2 && side) g.set(hx,cur,102);
                else if(g.fg(hx,cur)!=974) g.set(hx,cur,0);
                if(!g.bg(hx+1,above)) break;
                if(cur<y && !g.fg(hx+1,cur)) break;
                // The reference tests the left column for the Obelisk but clears the right one.
                if(step==2 && !side) g.set(hx+1,cur,102);
                else if(g.fg(hx,cur)!=974) g.set(hx+1,cur,0);
                if(++step==3) { step=0; side=!side; }
                if(above==1 || !g.bg(hx,above-1)) break;
                cur=above--;
            }
        }
        y=next+(next<ground-1?1:0);
    }
    g.set(right?end-2:left+1,ground-1,972); // Ancient Stone Gate
    g.set(peak,top,0);
    const int r=g.rnd(2);
    g.drop(peak,top,r==0?976:970,1); // Sungate : Silver Idol
    world.weather=3;
}

// Terraformer::MakeHarvest @006d5cf0: MakeDefault plus a fully grown tree on every
// empty tile of the row above the dirt. Weather 6. PARTIAL: the random-seed pick
// depends on the historical ItemInfo table (see [U] notes).
inline void make_harvest(gameplay::World& world) {
    using namespace detail;
    Gen g{world};
    world.generate_default(); // MakeDefault(100,60) uses the same constants as (0,0)
    world.weather=6;
    const int row=int(float(H)*0.4f)-1;
    const int items=int(world.item_names.size()); // [I] ItemInfoManager size
    const uint64_t now=gameplay::World::clock_ms();
    for(int x=0;x<W;++x) {
        if(g.fg(x,row)) continue;
        int pick=-1, found=0;
        unsigned best=101;
        // Pick the rarest of three acceptable random seeds.
        for(int guard=0;found<3 && items>2 && guard<100000;++guard) { // [I] guard
            int id=g.rr(2,items);
            id+=(id&1)==0;
            // [U] GetBaseItem @00773a20 (variant collapsing) treated as identity;
            // IsValidItem @00775c40 approximated as "a seed in the catalog".
            if(id>=items || id>=int(world.item_actions.size()) || world.item_actions[size_t(id)]!=19) continue;
            const uint16_t fl=world.flags_of(uint16_t(id));
            const unsigned rarity=world.rarity_of(uint16_t(id));
            // [U] the reference also rejects splice parents 611/4455 and keeps seedless
            // seeds with both parents set; parents are not in World, so seedless is rejected.
            if(rarity>=100 || (fl&0x4400) || (fl&gameplay::World::seedless)) continue;
            ++found;
            if(rarity<=best) { pick=id; best=rarity; }
        }
        if(g.rnd(100)>35) {
            static const uint16_t autumn[6]={
                3081, // Autumn Viney Block Seed
                3083, // Autumn Viney Wallpaper Seed
                3085, // Autumn Leaf Block Seed
                5111, // Pinecone Seed
                5093, // Acorn Seed
                5097, // Maple Leaf Seed
            };
            pick=autumn[g.rnd(6)];
        }
        if(pick<0) continue; // [I] no catalog seed found
        const auto seed=uint16_t(pick);
        const long i=Gen::at(x,row);
        g.set(x,row,0);
        world.foreground[size_t(i)]=seed; // Tile::PlantTree; flag 0x10 comes from trees
        // GetTreeSpawnInfo @008ade10
        int fruit;
        if(seed==0x6ff || seed==0xb32 || seed==0xb64) fruit=1;
        else if(seed==0x6fb || seed==0x6fd || seed==0x1167) fruit=0;
        else { const int f=g.rr(1,5); fruit=f>0?f:1; } // max_fruit (ItemInfo+100) is 0 in the item file, so the default 5
        const bool seeds=!(world.flags_of(seed)&gameplay::World::seedless)
            && g.rnd(int(world.rarity_of(seed)>>2)+3)==0;
        gameplay::World::Tree tree{};
        tree.planted=now;
        tree.duration=seed<world.item_grow_seconds.size()?world.item_grow_seconds[seed]:0;
        tree.fruit=uint8_t(fruit);
        tree.drops_seed=seeds;
        tree.initial_age=tree.duration; // TileExtra::ModGrowth(grow,grow): fully grown [I]
        world.trees[size_t(i)]=tree;
    }
}

// Terraformer::MakeMars @006d6020. Weather 7.
inline void make_mars(gameplay::World& world) {
    using namespace detail;
    Gen g{world}; g.clear();
    constexpr int bottom=54;
    const int surface=int(float(H)*0.4f), lo=surface-5, hi=surface+5; // 24, 19, 29
    for(int x=0,cur=surface;x<W;++x) {
        const int r=g.rr(-1,2);
        cur=std::min(std::max(cur+r,lo),hi);
        g.fill_rect(x,cur,x+1,H,1132,14); // Martian Soil, Cave Background
    }
    const int rocks=g.rr(50,100);
    for(int i=0;i<rocks;++i) for(int tries=100;tries;--tries) {
        const int x=g.rr(0,W), y=g.rr(lo,bottom);
        if(g.fg(x,y)!=1132) continue;
        g.set(x,y-1,1134); // Mars Rock
        break;
    }
    g.fill_rect(0,bottom,W,H,8,-1);             // Bedrock
    g.fill_rect_random(1,H-10,W-1,bottom,440,-1,30); // Ice
    const int door=g.rr(3,W-3);
    int y=hi;
    while(y>0 && g.bg(door,y)) --y; // [I] y>0 guard
    g.door(door,y);
    const int trees=g.rr(5,30);
    for(int i=0;i<trees;++i) for(int tries=100;tries;--tries) {
        const int x=g.rr(0,W);
        int ty=hi;
        if(g.bg(x,hi)) { ty=hi-1; while(ty>0 && g.bg(x,ty)) --ty; } // [I] ty>0 guard
        if(g.fg(x,ty)) continue;
        g.set(x,ty,1138); // Martian Tree
        break;
    }
    world.weather=7;
}

// Terraformer::MakeEmpty @006d64f0: bedrock floor and a door on either edge.
// Weather 0 (written explicitly by the reference).
inline void make_empty(gameplay::World& world) {
    using namespace detail;
    Gen g{world}; g.clear();
    g.fill_rect(0,H-6,W,H,8,-1); // Bedrock
    g.set(g.rnd(2)==0?0:W-1,H-7,6); // Main Door, already on bedrock
    world.weather=0;
}

// Terraformer::MakeUndersea @006d66d0. Weather 14.
inline void make_undersea(gameplay::World& world) {
    using namespace detail;
    Gen g{world}; g.clear();
    constexpr int bottom=54;
    const int surface=int(float(H)*0.6f), lo=surface-5, hi=surface+5; // 36, 31, 41
    for(int i=0;i<bottom*W;++i) g.flag(i%W,i/W,water);
    for(int x=0,cur=surface;x<W;++x) {
        const int r=g.rr(-1,2);
        cur=std::min(std::max(cur+r,lo),hi);
        g.fill_rect(x,cur,x+1,H,1536,850); // Deep Sand, Ocean Rock
    }
    const int rocks=g.rr(50,100);
    for(int i=0;i<rocks;++i) for(int tries=100;tries;--tries) {
        const int x=g.rr(0,W), y=g.rr(lo,bottom);
        if(g.fg(x,y)!=1536) continue;
        g.set(x,y-1,1538); // Deep Rock
        break;
    }
    g.fill_rect(0,bottom,W,H,8,-1); // Bedrock
    for(int left=12;left;--left) for(int tries=100;tries;--tries) {
        const int x=g.rr(0,W);
        int y=0;
        while(y<H && !g.fg(x,y)) ++y;
        if(y<H) { coral(g,x,y-1); break; }
    }
    const int sharks=g.rr(1,15);
    for(int i=0;i<sharks;++i) for(int tries=100;tries;--tries) {
        const int x=g.rr(0,W), y=g.rr(0,surface);
        if(g.fg(x,y)) continue;
        g.set(x,y,1520); // Great White Shark
        if(g.rnd(2)!=0) g.flag(x,y,0x20);
        break;
    }
    const int jellies=g.rr(1,7);
    for(int i=0;i<jellies;++i) for(int tries=100;tries;--tries) {
        const int x=g.rr(0,W);
        int y=g.rr(0,surface);
        if(g.fg(x,y)) continue;
        const int r=g.rnd(2);
        g.set(x,y,1522); // Jellyfish
        if(r==0) {
            g.flag(x,y,0x20);
            while(g.rnd(3)!=0) {
                if(++y>=H) break; // [I] the reference has no bound
                if(!g.fg(x,y)) g.set(x,y,1522);
                g.flag(x,y,0x20);
            }
        } else {
            bool done=false;
            while(!done && g.rnd(3)!=0) for(;;) {
                if(++y>=H) { done=true; break; } // [I] the reference has no bound
                if(g.fg(x,y)) break;
                g.set(x,y,1522);
                if(g.rnd(3)==0) { done=true; break; }
            }
        }
        break;
    }
    const int door=g.rr(3,W-3);
    int y=hi;
    while(y>0 && g.bg(door,y)) --y; // [I] y>0 guard
    g.door(door,y);
    for(;;) {
        const int x=g.rr(0,W);
        int cy=hi;
        bool retry=false;
        while(g.bg(x,cy) || g.fg(x,cy)) { if(cy==0) { retry=true; break; } --cy; }
        if(retry || cy==0) continue;
        g.set(x,cy,1530); // Giant Clam
        // 1518 Diving Bell, 1520 Great White Shark, 1522 Jellyfish, 1524 Wetsuit Pants,
        // 1526 Wetsuit Top, 1528 Sunken Anchor
        g.drop(x,cy,uint16_t(g.rr(0,6)*2+1518),1);
        break;
    }
    const int weeds=g.rr(5,30);
    for(int i=0;i<weeds;++i) for(int tries=100;tries;--tries) {
        const int x=g.rr(0,W);
        int ty=hi;
        if(g.bg(x,hi)) { ty=hi-1; while(ty>0 && g.bg(x,ty)) --ty; } // [I] ty>0 guard
        if(g.fg(x,ty)) continue;
        g.set(x,ty,g.rnd(50)==0?1528:846); // Sunken Anchor : Seaweed
        break;
    }
    world.weather=14;
}

// Terraformer::MakeJungle @006d6f50: deep sand, a temple with rooms, a statue, foliage
// and sequoia backgrounds. Weather 32.
inline void make_jungle(gameplay::World& world) {
    using namespace detail;
    Gen g{world}; g.clear();
    constexpr int bottom=54;
    const int sand=int(float(H)*0.6f), lo=sand-5, hi=sand+5; // 36, 31, 41
    for(int x=0,cur=sand;x<W;++x) {
        const int r=g.rr(-1,2);
        cur=std::min(std::max(cur+r,lo),hi);
        g.fill_rect(x,cur,x+1,H,1536,14); // Deep Sand, Cave Background
    }
    const int rocks=g.rr(20,50);
    for(int i=0;i<rocks;++i) for(int tries=100;tries;--tries) {
        const int x=g.rr(0,W), y=g.rr(lo,bottom);
        if(g.fg(x,y)!=1536) continue;
        g.set(x,y-1,1538); // Deep Rock
        break;
    }
    g.fill_rect(0,bottom,W,H,8,-1);              // Bedrock
    g.fill_rect_random(1,H-10,W-1,bottom,4,-1,30); // Lava
    world.weather=32;
    const int base=int(float(H)*0.75f); // _DAT_0092c37c = 0.75f -> 45
    const bool b=g.rnd(2)!=0;
    int width=g.rr(W/4,W/2);
    width-=(width&1)==0;
    // [I] reference bug kept: RandomRange(0,~width), i.e. [0,width].
    const int left=b?g.rr(0,~width):g.rr(1,W-width-1);
    int half=width/2;
    if(base-1<=half+1) { width=base*2-5; half=width/2; }
    const int steps=(width+1)/2, layers=steps+1, end=width+left;
    for(int c=0;c<layers;++c) {
        if(c<steps-1) {
            int xl=left, xr=end-c;
            if((c&1)==0) { xr=end+1-c; xl=left-1; }
            xl+=c;
            for(int x=xl;x<xr;++x) {
                g.fill_rect(x,base-c,x+1,base,4702,434); // Ancient Block, Sandstone Wall
                if(b?x==end-1:x==left) { g.set(x,base-1,0); g.set_bg(x,base-1,0); }
            }
        } else {
            for(int x=left-2+steps;x<end-steps+2;++x) g.fill_rect(x,base-c,x+1,base,4702,434);
        }
    }
    const int center=left+half, inner=half+1, top=base-layers;
    int y=top;
    while(y<base) {
        const int rows=g.rr(1,5);
        const int v=width+(y+rows-base+1)*2;
        int lo2,hi2,wmin,wmax;
        if(v<2) { lo2=-1; hi2=1; wmax=3; wmin=2; }
        else { wmin=v>>2; hi2=v>>1; wmax=v+1; lo2=-(v/2); if(wmin<2) wmin=2; }
        const int room_w=g.rr(wmin,wmax);
        int room_x=g.rr(lo2+center,hi2+center-room_w);
        if(base<=y+rows) room_x=b?end-room_w:left;
        const int room_end=room_w+room_x;
        auto margin=[&](int d) { return d<half?d:inner; };
        int row=y, depth=base-y;
        for(int k=rows;k>0;--k,++row,--depth) {
            const int r3=g.rnd(3);
            bool snake=k==1, spikes=false;
            if(k==1 && y<row-1 && row+1<base-1 && g.rnd(5)==0) { snake=false; spikes=true; }
            const int m=margin(depth);
            for(int x=room_x;x<room_end;++x) {
                if(base<=row || row<=top || x<=left+m || end-m-1<=x) continue;
                g.set(x,row,spikes?162:0); // Death Spikes or air
                if(r3==0) g.set_bg(x,row,436); // Wall Like An Egyptian
                if(!spikes && g.rnd(4)==0) g.set(x,row,4798); // Overgrown Vines
            }
            if(snake) {
                if(row<base && top<row) {
                    for(int t=20;t;--t) {
                        const int x=g.rr(0,room_w)+room_x;
                        if(x<end-m-1 && left+m<x && !g.fg(x,row)) { g.set(x,row,4800); break; } // Hanging Snake
                    }
                } else for(int t=20;t;--t) g.rr(0,room_w);
            }
        }
        const int next=y+rows;
        const int q=room_w/4;
        int cap=2;
        if(q>0) cap=q<4?q+1:4;
        const int shafts=g.rr(1,cap);
        for(int i=0;i<shafts;++i) {
            const int hx=g.rr(room_x,room_w-1+room_x);
            g.rnd(2); // drawn and unused by the reference
            int cur=next-1, d=base-next;
            if(2<next-1) do {
                const int m=margin(++d);
                if(base<=cur || cur<=top || hx<=left+m || end-m-1<=hx) break;
                const uint16_t f=g.fg(hx,cur);
                if(cur<y && f==0) break;
                if(f!=974) g.set(hx,cur,0); // Obelisk check copied from MakeDesert
                --cur;
            } while(cur!=2);
        }
        y=next+(next<base-1?1:0);
    }
    int ex;
    if(b) {
        g.set(left+1+half,base-steps+1,4698); // Locked Adventure Door
        ex=width-1+left;
    } else {
        g.set(left-1+half,base-steps+1,4698);
        ex=left;
    }
    g.set(ex,base-1,1536);    // Deep Sand plugs the entrance
    g.set_bg(ex,base-1,14);   // Cave Background
    int tx=left+g.rr(2,width-2);
    for(int t=49;t && g.fg(tx,base-1)==4702;--t) tx=left+g.rr(2,width-2);
    g.set(tx,base-1,0);
    const int r=g.rnd(2);
    g.drop(tx,base-1,r==0?4714:4778,1); // Minecart : Adventurer's Whip
    g.set(center,top+2,0);
    g.set(center,top+3,0);
    // Statue: scan a column up from the bottom for the first open background; give
    // up on that column at the temple walls.
    int sx=0, ground_y=0;
    for(;;) {
        sx=g.rr(4,W-5);
        int sy=H-1;
        bool open=false;
        for(;;) {
            const uint16_t bgid=g.bg(sx,sy);
            if(bgid==0) { open=true; break; }
            if(bgid==434 || bgid==436 || --sy<0) break;
        }
        if(!open) continue;
        // [I] the reference re-reads tile (sx,sy) twice here (likely meant sx..sx+2),
        // so this only rejects a main door and always yields sy+3.
        bool bad=false;
        ground_y=sy+1;
        for(int k=0;k<2;++k) {
            const uint16_t bgid=g.bg(sx,sy);
            if(bgid==434 || bgid==436 || g.fg(sx,sy)==6) { bad=true; break; }
            ground_y+=bgid==0;
        }
        if(!bad) break;
    }
    g.set_tile(sx+1,ground_y-5,1696); // Adventure Item - Key
    for(int c=0;c<=2;++c) {
        const int cx=sx+c;
        int k=0;
        for(int row=ground_y-2;row>=ground_y-4;--row,++k) {
            if(k==0) { g.set_tile(cx,row,4792); g.flag(cx,row,0x40); } // Statue Mouth
            else if(k==1) {
                if(c==0) { g.set_tile(cx,row,4786); g.flag(cx,row,0x20); } // Statue Eye
                else g.set_tile(cx,row,c==1?4790:4786);                  // Statue Nose : Eye
            } else {
                if(c==0) { g.set_tile(cx,row,4788); g.flag(cx,row,0x20); } // Statue Headdress
                else g.set_tile(cx,row,c==1?4784:4788);                  // Statue Block : Headdress
            }
        }
    }
    // Foliage hanging from the top of every column, then a fern or palm on the
    // first solid tile below it.
    for(int x=0;x<W;++x) {
        int len=g.rr(1,4);
        if(g.rnd(5)==0) len=g.rr(5,9);
        for(int fy=0;fy<=len;++fy) g.set(x,fy,1104); // Foliage
        int fy=0;
        uint16_t f=0;
        for(;fy<H;++fy) { f=g.fg(x,fy); if(f && f!=1104) break; }
        if(fy==H) f=g.fg(x,H-1); // reference re-reads the last tile
        if(f==6 || (f&0xfffb)==4784 || f==1696 || fy-1<0) continue;
        const int r=g.rnd(4);
        if(r<2) continue;
        g.set(x,fy-1,r==2?4782:854); // Jungle Fern : Palm Tree
        if(g.rnd(2)!=0) g.flag(x,fy-1,0x20);
    }
    // Sequoia Tree backgrounds (1102) in random strips down to the deep sand.
    for(int x=0;;) {
        int ground=0;
        const int span=g.rr(1,5), stop=x+span;
        bool temple=false;
        for(int xx=x;xx<stop;++xx) for(int fy=0;fy<H;++fy) {
            if(!Gen::in(xx,fy)) continue; // GetTileSafe returns null
            const uint16_t f=g.fg(xx,fy);
            if(f==4702) { temple=true; break; }
            if(f==1536) { if(ground<fy) ground=fy; break; }
        }
        if(!temple && ground-1<H-5) {
            // Columns past x=99 wrap into the next row like the reference's raw index.
            for(;x<stop;++x) for(int fy=0;fy<ground;++fy) g.set_bg(x,fy,1102);
            x=stop+g.rr(1,4);
        } else x+=span/2;
        if(W<=x) break;
    }
    int dx, dy;
    for(;;) {
        uint16_t f;
        do { dx=g.rr(2,W-2); dy=hi; f=g.fg(dx,dy); } while((f&0xfffd)!=1536);
        while((f&0xfffd)==1536 && dy>0) f=g.fg(dx,--dy); // [I] dy>0 guard
        if(f!=4792) break;
    }
    g.door(dx,dy);
}

// Terraformer::MakeCave @006da380: solid cave dirt carved by random walkers, then
// decorations; the door is on the top row. Weather 0 (left by World::Clear).
inline void make_cave(gameplay::World& world) {
    using namespace detail;
    Gen g{world}; g.clear();
    const int floor=H-6, inner_bottom=H-7; // 54, 53
    for(int i=W;i<floor*W;++i) {
        const int x=i%W, y=i/W;
        g.set_bg(x,y,3556); // Dark Cave Background
        g.set(x,y,3564);    // Cave Dirt
        if(g.rnd(4)==0) g.flag(x,y,0x40);
        if(g.rnd(4)==0) g.flag(x,y,0x100);
    }
    static const int ddx[4]={1,0,-1,0}, ddy[4]={0,1,0,-1};
    auto inside=[&](int x,int y) { return Gen::in(x,y) && x!=0 && x!=W-1 && y>=2 && y<inner_bottom; };
    struct P { int x,y; };
    std::vector<P> walkers{{W>>1,H>>1}};
    const int target=W*H*40/100;
    int budget=1000001, carved=0, alive=1;
    while(carved<target) {
        if(--budget==0) break;
        if(walkers.empty()) continue;
        for(size_t i=0;i<walkers.size();++i) {
            if(walkers[i].x==-1) continue;
            int state[4], open=0;
            for(int d=0;d<4;++d) {
                const int nx=walkers[i].x+ddx[d], ny=walkers[i].y+ddy[d];
                if(!inside(nx,ny)) state[d]=0;
                else if(g.fg(nx,ny)==3564) { state[d]=2; ++open; }
                else state[d]=1;
            }
            if(open==0) {
                if(alive!=1) { --alive; walkers[i].x=-1; continue; }
                for(int& s:state) if(s==1) s=2;
            }
            int d=g.rnd(4);
            int spin=0;
            while(state[d]!=2 && spin<4) { d=(d+1)%4; ++spin; }
            if(state[d]!=2) continue; // [I] the reference would spin forever
            walkers[i].x+=ddx[d]; walkers[i].y+=ddy[d];
            g.set(walkers[i].x,walkers[i].y,0);
            ++carved;
            if(g.rnd(100)<8 && alive<20) {
                g.rnd(4); // drawn and unused by the reference
                size_t slot=0;
                while(slot<walkers.size() && walkers[slot].x!=-1) ++slot;
                if(slot==walkers.size()) {
                    const int ny=g.rr(2,inner_bottom), nx=g.rr(1,W-1);
                    walkers.push_back({nx,ny});
                } else {
                    walkers[slot].x=g.rr(1,W-1);
                    walkers[slot].y=g.rr(2,inner_bottom);
                }
                ++alive;
            }
        }
        if(target<=carved) break;
    }
    auto dirt_around=[&](int x,int y) {
        int n=0;
        for(int d=0;d<4;++d) {
            const int nx=x+ddx[d], ny=y+ddy[d];
            n+=inside(nx,ny) && g.fg(nx,ny)==3564;
        }
        return n;
    };
    for(int x=1;x<W-1;++x) for(int y=2;y<inner_bottom;++y)
        if(g.fg(x,y)==3564 && dirt_around(x,y)==0) g.set(x,y,0);
    for(int x=1;x<W-1;++x) for(int y=2;y<inner_bottom;++y)
        if(g.fg(x,y)==0 && dirt_around(x,y)>1 && g.rnd(3)==0) g.set(x,y,3564);
    // Aqua Cave Crystals (3584) beside open air; the 21st becomes a 10-19 drop when
    // fewer than 40 are rolled.
    const int crystals=g.rr(30,50);
    for(int i=0;i<crystals;++i) for(int tries=0;tries<100;++tries) {
        const int x=g.rr(1,W-1), y=g.rr(2,inner_bottom);
        if(g.fg(x,y)!=3564) continue;
        bool close_by=false;
        for(int d=0;d<4;++d) close_by=close_by || g.fg(x+ddx[d],y+ddy[d])==3584;
        if(close_by) continue;
        static const int order[4]={3,0,1,2};
        int pick=-1;
        for(int d:order) if(g.fg(x+ddx[d],y+ddy[d])==0) { pick=d; break; }
        if(pick<0) continue;
        const int px=x+ddx[pick], py=y+ddy[pick];
        if(i==20 && crystals<40) g.drop(px,py,3584,uint8_t(g.rr(10,20)));
        else g.set(px,py,3584);
        break;
    }
    const int mites=g.rr(5,30);
    for(int i=0;i<mites;++i) for(int tries=0;tries<100;++tries) {
        const int x=g.rr(2,W-2), y=g.rr(2,inner_bottom);
        if(g.fg(x,y)!=3564 || g.fg(x,y-1)) continue;
        g.set(x,y-1,3568); // Stalagmite
        break;
    }
    const int tites=g.rr(5,30);
    for(int i=0;i<tites;++i) for(int tries=0;tries<100;++tries) {
        const int x=g.rr(2,W-2), y=g.rr(2,inner_bottom);
        if(g.fg(x,y)!=3564 || g.fg(x,y+1)) continue;
        g.set(x,y+1,3570); // Stalactite
        break;
    }
    // Cave Platforms (3572) running sideways from a dirt tile.
    const int ledges=g.rr(5,30);
    for(int i=0;i<ledges;++i) for(int tries=100;tries;--tries) {
        const int x=g.rr(1,W-1), y=g.rr(2,inner_bottom);
        if(g.fg(x,y)!=3564) continue;
        const int r=g.rnd(2);
        const int first=ddx[r*2], second=ddx[2-r*2];
        int dir=0;
        if(!g.fg(x+first,y)) dir=first;
        else if(!g.fg(x+second,y)) dir=second;
        else continue;
        const int len=g.rr(1,5);
        if(len>1 && !g.fg(x+dir,y)) {
            int px=x+dir;
            for(int k=1;;) {
                g.set(px,y,3572);
                if(++k==len) break;
                px+=dir;
                if(g.fg(px,y)) break;
            }
        }
        break;
    }
    // Cave Columns (3566) rising from dirt through air, crystals and stalactites.
    const int columns=g.rr(5,10);
    for(int i=0;i<columns;++i) for(int tries=100;tries;--tries) {
        const int x=g.rr(2,W-2), y=g.rr(2,inner_bottom);
        if(g.fg(x,y)!=3564 || g.fg(x,y-1)) continue;
        int cy=y-1;
        uint16_t f;
        do {
            g.set(x,cy,3566);
            if(--cy<0) break; // [I] the reference has no bound (row 1 stays dirt)
            f=g.fg(x,cy);
        } while(f==0 || f==3584 || f==3570);
        break;
    }
    // Deep Iron (3608) inside solid dirt; an exposed pick ends this attempt.
    const int irons=g.rr(5,10);
    for(int i=0;i<irons;++i) for(int tries=100;tries;) {
        const int x=g.rr(2,W-2), y=g.rr(2,inner_bottom);
        if(g.fg(x,y)!=3564) { --tries; continue; }
        bool solid=true;
        for(int d=0;d<4;++d) solid=solid && g.fg(x+ddx[d],y+ddy[d])==3564;
        if(!solid) break;
        g.set(x,y,3608);
        if(--tries==0) break;
    }
    // Golden Treasure Hoard (3604) on a low dirt ledge; (2,53) after 1000 misses.
    for(int attempt=1;;++attempt) {
        const int x=g.rr(2,W-2), y=g.rr(H-13,inner_bottom);
        if(Gen::in(x,y) && g.fg(x,y)==3564
            && (g.fg(x-1,y-1)==3564 || g.fg(x+1,y-1)==3564) && !g.fg(x,y-1)) {
            g.set(x,y-1,3604);
            if(g.rnd(2)!=0) g.flag(x,y-1,0x20);
            break;
        }
        if(attempt>999) { g.set(2,inner_bottom,3604); break; }
    }
    g.fill_rect(0,floor,W,H,8,-1); // Bedrock
    const int door=g.rr(3,W-3);
    g.set(door,0,6); // Main Door
    g.set(door,1,8); // Bedrock
    g.set_bg(door,1,0);
    const int shaft=door<(W>>1)?door+3:door-3;
    g.set(shaft,1,0);
    g.set(shaft,2,0);
    g.set(shaft,2,696); // Torch
    g.flag(shaft,2,0x40);
    g.drop(shaft,2,3578,10); // Hand Torch x10
    g.set(shaft,3,0);
    g.set(shaft,4,0);
}

// Terraformer::TerraformAsType @006db710. Unknown types leave the world unchanged.
inline void make(gameplay::World& w,Type type) {
    switch(type) {
        case standard: w.weather=0; w.generate_default(); return; // MakeDefault @006d4240
        case beach: make_beach(w); return;
        case desert: make_desert(w); return;
        case harvest: make_harvest(w); return;
        case mars: make_mars(w); return;
        case empty: make_empty(w); return;
        case undersea: make_undersea(w); return;
        case cave: make_cave(w); return;
        case jungle: make_jungle(w); return;
    }
}
} // namespace terraformer
