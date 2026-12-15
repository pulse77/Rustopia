/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* NetAvatar::ProcessJumpKey() */

void __thiscall NetAvatar::ProcessJumpKey(NetAvatar *this)

{
  uint uVar1;
  long lVar2;
  bool bVar3;
  bool bVar4;
  short sVar5;
  WorldTileMap *pWVar6;
  Tile *this_00;
  ulong uVar7;
  long lVar8;
  GameLogicComponent *pGVar9;
  float local_80;
  float fStack_7c;
  undefined4 local_78;
  undefined4 local_74;
  float local_70;
  float fStack_6c;
  float local_68;
  float fStack_64;
  float local_60;
  float fStack_5c;
  long local_58;
  
  lVar2 = ___stack_chk_guard;
                    /* try { // try from 00a96948 to 00b9695b has its CatchHandler @ 00a97610 */
                    /* try { // try from 00a96960 to 00b9698f has its CatchHandler @ 00a975c0 */
  local_58 = ___stack_chk_guard;
  if (this[0x151] == (NetAvatar)0x0) goto LAB_00a96b5c;
  NetMoving::GetCollisionRectWorld();
  pWVar6 = (WorldTileMap *)GetTileMap();
                    /* try { // try from 00a96990 to 00b969a7 has its CatchHandler @ 00a9761c */
  local_70 = local_68 + (local_60 - local_68) * 0.5;
  fStack_6c = fStack_64 + (fStack_5c - fStack_64) * 0.5;
  this_00 = (Tile *)WorldTileMap::GetTileAtWorldPos(pWVar6,&local_70);
  if (this_00 == (Tile *)0x0) {
    bVar3 = false;
    bVar4 = false;
  }
  else {
    sVar5 = Tile::GetItemID(this_00);
    bVar3 = sVar5 == 0x1a5c;
                    /* try { // try from 00a969d0 to 00b969db has its CatchHandler @ 00a97794 */
    sVar5 = Tile::GetItemID(this_00);
    bVar4 = sVar5 == 0x1f10;
  }
  uVar7 = (**(code **)(*(long *)this + 0x40))(this);
                    /* try { // try from 00a96a08 to 00b96a37 has its CatchHandler @ 00a97768 */
  if (((((uVar7 & 1) == 0) && (this[0x188] == (NetAvatar)0x0)) && (this[0x20c] == (NetAvatar)0x0))
     && (((byte)this[0x1b8] & 1) == 0)) {
                    /* try { // try from 00a96a38 to 00b96a73 has its CatchHandler @ 00a95f5c */
    if ((*(float *)(this + 0x140) + *(float *)(this + 0x14c) * -0.5 <= 0.0) &&
       (this[0x158f] == (NetAvatar)0x0)) goto LAB_00a96b5c;
    if (!bVar3 && this[0x1d1] == (NetAvatar)0x0) {
      lVar8 = GetWorldRenderer();
      lVar8 = World::GetGravityJammerTile(*(World **)(lVar8 + 8));
      if (lVar8 == 0) goto LAB_00a96b5c;
      lVar8 = GetWorldRenderer();
                    /* try { // try from 00a96a74 to 00b96a8b has its CatchHandler @ 00a976b0 */
      lVar8 = World::GetGravityJammerTile(*(World **)(lVar8 + 8));
      if ((*(byte *)(lVar8 + 8) >> 6 & 1) == 0) goto LAB_00a96b5c;
    }
  }
  if (((byte)this[0x1d1] != 0) && (*(long *)(this + 0x168) == 0)) {
    *(uint *)(this + 0x17c) = *(uint *)(this + 0x17c) | 0x100000;
  }
                    /* try { // try from 00a96ab4 to 00b96abf has its CatchHandler @ 00a97798 */
  if ((*(long *)(this + 0x1b30) != 0) &&
     (uVar1 = *(uint *)(*(long *)(this + 0x1b30) + 8), (uint)(byte)this[0x1d1] != (uVar1 >> 10 & 1))
     ) {
    *(undefined4 *)(this + 0x248) = 0xe;
    uVar7 = CanMessageT4(this);
    if ((uVar7 & 1) != 0) {
      pGVar9 = (GameLogicComponent *)GetGameLogic();
      local_78 = *(undefined4 *)(this + 8);
                    /* try { // try from 00a96aec to 00b96b1b has its CatchHandler @ 00a9776c */
      local_74 = *(undefined4 *)(this + 0xc);
      local_80 = (float)(uVar1 >> 0x10 & 0xff);
      fStack_7c = (float)(uVar1 >> 0x18);
      GameLogicComponent::MessageHandlerT4(pGVar9,&local_78,&local_80,0xe,0);
    }
  }
  lVar8 = GetWorldRenderer();
  lVar8 = World::GetGravityJammerTile(*(World **)(lVar8 + 8));
  if (lVar8 == 0) {
LAB_00a96b2c:
    if ((bool)(bVar3 | bVar4)) goto LAB_00a96b38;
  }
  else {
    lVar8 = GetWorldRenderer();
    lVar8 = World::GetGravityJammerTile(*(World **)(lVar8 + 8));
    if ((*(byte *)(lVar8 + 8) >> 6 & 1) == 0) goto LAB_00a96b2c;
LAB_00a96b38:
    this[0x20c] = (NetAvatar)0x1;
  }
  OnJump(this);
  if (*(long *)(this + 0x168) == 0) {
    *(uint *)(this + 0x17c) = *(uint *)(this + 0x17c) | 0x80;
  }
LAB_00a96b5c:
  this[0x151] = (NetAvatar)0x0;
  this[0x188] = (NetAvatar)0x0;
  if (lVar2 == local_58) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
