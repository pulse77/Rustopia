/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* World::LoadFromMem(unsigned char*, bool) */

void __thiscall World::LoadFromMem(World *this,uchar *param_1,bool param_2)

{
  WorldTileMap *this_00;
  World *pWVar1;
  ushort uVar2;
  long lVar3;
  int iVar4;
  Tile *this_01;
  undefined8 uVar5;
  World *pWVar6;
  long lVar7;
  World *pWVar8;
  int local_4c;
  long local_48;
  
  lVar3 = ___stack_chk_guard;
                    /* try { // try from 00948380 to 00a4838b has its CatchHandler @ 009485ec */
  local_48 = ___stack_chk_guard;
  Clear(this);
  uVar2 = *(ushort *)param_1;
  *(ushort *)(this + 8) = uVar2;
  local_4c = 2;
  if (0xb < uVar2) {
    LogError("World::LoadFromMem() m_version %d > LATEST_TILE_FORMAT_VERSION(%d) might be vital error."
             ,(ulong)uVar2,0xb);
  }
  *(undefined4 *)(this + 0x70) = *(undefined4 *)(param_1 + 2);
  local_4c = 6;
  MemorySerialize((string *)(this + 0x68),param_1,&local_4c,false);
                    /* try { // try from 009483f4 to 00a483fb has its CatchHandler @ 009484e0 */
  this_00 = (WorldTileMap *)(this + 0x10);
  WorldTileMap::Serialize(this_00,param_1,&local_4c,false,param_2,*(ushort *)(this + 8));
  iVar4 = WorldTileMap::GetTotalTileCount(this_00);
  if (iVar4 == 0) {
    LogError("Map %s failed load due to corruption",*(undefined8 *)(this + 0x68));
    uVar5 = 0;
  }
  else {
    WorldObjectMap::Serialize((WorldObjectMap *)(this + 0x48),param_1,&local_4c,false,param_2);
    if (2 < *(ushort *)(this + 8)) {
      *(undefined2 *)(this + 0x74) = *(undefined2 *)(param_1 + local_4c);
      *(undefined2 *)(this + 0x76) = *(undefined2 *)(param_1 + (local_4c + 2));
      *(undefined2 *)(this + 0x78) = *(undefined2 *)(param_1 + (local_4c + 4));
      *(undefined2 *)(this + 0x7a) = *(undefined2 *)(param_1 + (local_4c + 6));
      iVar4 = local_4c + 8;
      local_4c = local_4c + 0xc;
      *(undefined4 *)(this + 0x7c) = *(undefined4 *)(param_1 + iVar4);
    }
    WorldTileMap::RebuildIndexes(this_00);
    pWVar8 = *(World **)(this + 0x170);
                    /* try { // try from 00948498 to 00a484a3 has its CatchHandler @ 009485ec */
    pWVar1 = this + 0x170;
    pWVar6 = pWVar8;
    if (pWVar8 != pWVar1) {
      do {
        pWVar6 = *(World **)pWVar6;
      } while (pWVar6 != pWVar1);
      do {
        this_01 = *(Tile **)(pWVar8 + 0x10);
        lVar7 = *(long *)(this_01 + 0x28);
        if (lVar7 != 0) {
          *(undefined4 *)(lVar7 + 0x34) = 0;
        }
        Tile::RemoveFlag(this_01,0x40);
        pWVar8 = *(World **)pWVar8;
      } while (pWVar8 != pWVar1);
    }
    uVar5 = 1;
                    /* catch() { ... } // from try @ 009483f4 with catch @ 009484e0 */
    *(undefined2 *)(this + 8) = 0xb;
  }
  if (lVar3 != local_48) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail(uVar5);
  }
  return;
}
