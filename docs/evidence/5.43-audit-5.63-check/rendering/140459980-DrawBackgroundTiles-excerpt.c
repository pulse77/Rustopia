/* 5.63 FUN_140459980 = WorldRenderer::DrawBackgroundTiles (5.43 140ac2c40 by structure:
   weather 0x22 "Blocks", item flag 0x2000 / action 0x1c checks, DrawTile(...,bg=1)).
   Ghidra MCP decompile, 2026-12-19. Tile +0x50 background id, +0x5a background visual,
   +0x94 = 5.43 Tile::m_tileTint (same offset in 5.43 types.h; 5.43 only ever stores 0). */
      if (... background empty or item flag 0x2000 or dark-adventure case ...) {
          ...
          WorldRenderer::DrawTile
                    (param_1,uVar16 & 0xffff,iVar6,&uStackX_18,*(undefined4 *)(lVar5 + 0x94),0,1,0);
      }
      else {
        WorldRenderer::DrawTile
                  (param_1,*(undefined2 *)(lVar5 + 0x50),*(undefined2 *)(lVar5 + 0x5a),&uStackX_10,
                   *(undefined4 *)(lVar5 + 0x94),lVar5,1,0);
      }
/* The foreground pass (DrawTiles 140467fb0) passes the same tile +0x94 (see
   docs/research/5.63-audit/rendering.md row "Background dimming"). DrawTile 14045da90
   (docs/evidence/growfarm-gaps/14045da90-DrawTile.c lines 637-667): colour 0 -> default
   0xffffffff; background (param_7 != 0) item 0x646 (1606) -> renderer+0x3674 * 0x1010100 + 0xff;
   visual effect 0x24 -> overlay colour of item id+1; tile flags & 0xe000 -> paint colour. */
