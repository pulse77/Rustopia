/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* NetAvatar::gravity() */

void __thiscall NetAvatar::gravity(NetAvatar *this)

{
  bool bVar1;
  long lVar2;
  short sVar3;
  int iVar4;
  WorldTileMap *pWVar5;
  Tile *this_00;
  ulong uVar6;
  long lVar7;
  BaseApp *this_01;
  ushort uVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  float fVar14;
  float local_90;
  float fStack_8c;
  float local_88;
  float fStack_84;
  float local_80;
  float fStack_7c;
  long local_78;
  
  lVar2 = ___stack_chk_guard;
  local_78 = ___stack_chk_guard;
  *(undefined2 *)(this + 299) = 0;
  this[0x12d] = (NetAvatar)0x0;
  if (this[0x128] == (NetAvatar)0x0) {
    fVar9 = *(float *)(this + 0x1d8);
    fVar10 = *(float *)(this + 0x1e4);
  }
  else {
    fVar9 = *(float *)(this + 0x14c) * 0.5;
    if (0.0 < *(float *)(this + 0x140) - fVar9) {
      *(float *)(this + 0x140) = fVar9 + 0.0;
      *(float *)(this + 0x148) = *(float *)(this + 0x14c) + 0.0;
    }
    fVar10 = *(float *)(this + 0x1e4);
    fVar9 = *(float *)(this + 0x1d8);
    if (0.0 < fVar9 + fVar10 * -0.5) {
      this[0x150] = (NetAvatar)0x1;
      goto LAB_00a98e2c;
    }
  }
  fVar13 = DAT_015f8f8c;
  fVar11 = C_MAX_FALLING_SPEED;
  fVar9 = fVar9 - fVar10 * 0.5;
  NetMoving::GetCollisionRectWorld();
  pWVar5 = (WorldTileMap *)GetTileMap();
  local_90 = local_88 + (local_80 - local_88) * 0.5;
  fStack_8c = fStack_84 + (fStack_7c - fStack_84) * 0.5;
  this_00 = (Tile *)WorldTileMap::GetTileAtWorldPos(pWVar5,&local_90);
  if (0.0 < fVar9) {
    fVar10 = *(float *)(this + 0x140) + *(float *)(this + 0x14c) * -0.5;
    if (0.0 <= fVar10) {
      uVar8 = (ushort)(byte)this[0x179];
LAB_00a98840:
      if (uVar8 != 0) {
                    /* try { // try from 00a9886c to 00b988a3 has its CatchHandler @ 00a9886c
                       catch() { ... } // from try @ 00a9886c with catch @ 00a9886c
                       catch() { ... } // from try @ 00a988ec with catch @ 00a9886c */
        fVar9 = fVar9 + (C_PLAYER_FLOAT_POWER - DAT_015f8f9c * 0.5) *
                        (1.0 - (C_CONTROL_MOD_WHEN_HURT - DAT_015f8ffc * 0.5));
      }
      if (fVar10 < 0.0) goto LAB_00a988b4;
LAB_00a988e4:
      this[0x1b68] = (NetAvatar)0x0;
    }
    else {
      if ((*(ushort *)(this + 0x178) & 0xff) != 0) {
        uVar8 = *(ushort *)(this + 0x178) >> 8;
        goto LAB_00a98840;
      }
                    /* try { // try from 00a988a4 to 00b988b7 has its CatchHandler @ 00a989e4 */
      fVar9 = fVar9 + C_PLAYER_FLOAT_POWER + DAT_015f8f9c * -0.5;
LAB_00a988b4:
                    /* try { // try from 00a988bc to 00b988eb has its CatchHandler @ 00a98990 */
      if (this[0x1b68] == (NetAvatar)0x0) goto LAB_00a988e4;
      fVar9 = fVar9 * (1.0 - *(float *)(this + 0x1b6c));
      *(float *)(this + 0x1b6c) = *(float *)(this + 0x1b6c) * 0.5625;
    }
                    /* try { // try from 00a988ec to 00b989ff has its CatchHandler @ 00a9886c */
    if (fVar10 <= 0.0) {
      bVar1 = false;
    }
    else {
      sVar3 = *(short *)(this + 0x286);
      if ((((sVar3 == 0x3fc) || (sVar3 == 0x1b7a)) || (sVar3 == 0x1e10)) ||
         ((sVar3 == 0x754 || (*(short *)(this + 0x282) == 0x1be8)))) {
        if (this[0x178] == (NetAvatar)0x0) {
          bVar1 = false;
        }
        else if (this[0x1d1] == (NetAvatar)0x0) {
          if (((byte)this[0x1ba] & 1) == 0) {
            if (*(long *)(this + 0x168) == 0) {
              bVar1 = true;
              *(uint *)(this + 0x17c) = *(uint *)(this + 0x17c) | 0x40000;
              this[299] = (NetAvatar)0x1;
              fVar9 = fVar9 * (C_PARASOL_GRAV_REDUCE_MOD + DAT_015f905c * -0.5);
              if (fVar10 <= 0.0) goto LAB_00a98b00;
            }
            else {
              bVar1 = true;
              this[299] = (NetAvatar)0x1;
              fVar9 = fVar9 * (C_PARASOL_GRAV_REDUCE_MOD + DAT_015f905c * -0.5);
                    /* catch() { ... } // from try @ 00a988bc with catch @ 00a98990 */
            }
          }
          else {
            bVar1 = false;
          }
        }
        else {
          bVar1 = false;
        }
      }
      else {
        bVar1 = false;
      }
      if (((*(short *)(this + 0x282) == 0xc02) || (*(short *)(this + 0x27c) == 0x149e)) &&
         ((this[0x178] != (NetAvatar)0x0 &&
          ((this[0x1d1] == (NetAvatar)0x0 && (((byte)this[0x1ba] & 1) == 0)))))) {
        if (*(long *)(this + 0x168) == 0) {
          *(uint *)(this + 0x17c) = *(uint *)(this + 0x17c) | 0x40000;
        }
        if (!bVar1) {
                    /* catch() { ... } // from try @ 00a988a4 with catch @ 00a989e4 */
          fVar9 = fVar9 * (C_PARASOL_GRAV_REDUCE_MOD + DAT_015f905c * -0.5);
        }
                    /* try { // try from 00a98a00 to 00b98bff has its CatchHandler @ 00a98a00
                       catch() { ... } // from try @ 00a98a00 with catch @ 00a98a00
                       catch() { ... } // from try @ 00a98c2c with catch @ 00a98a00
                       catch() { ... } // from try @ 00a9954c with catch @ 00a98a00
                       catch() { ... } // from try @ 00a99ba8 with catch @ 00a98a00 */
        bVar1 = true;
        if (fVar10 <= 0.0) goto LAB_00a98b00;
      }
      sVar3 = *(short *)(this + 0x288);
      if ((((((((sVar3 == 0x6e2) || (sVar3 == 0x1310)) || (*(short *)(this + 0x280) == 0x1352)) ||
             ((*(short *)(this + 0x282) == 0x18e4 || (sVar3 == 0x6f8)))) ||
            ((sVar3 == 0x1456 || ((sVar3 == 0x205e || (*(short *)(this + 0x27c) == 0x14ca)))))) ||
           (*(short *)(this + 0x28a) == 0x156a)) ||
          (((sVar3 == 0x1a66 || (sVar3 == 0x2168)) ||
           (uVar6 = ItemInfo::IsElepant((uint)*(ushort *)(this + 0x284)), (uVar6 & 1) != 0)))) &&
         (((this[0x178] != (NetAvatar)0x0 && (this[0x1d1] == (NetAvatar)0x0)) &&
          (((byte)this[0x1ba] & 1) == 0)))) {
        if (*(long *)(this + 0x168) == 0) {
          *(uint *)(this + 0x17c) = *(uint *)(this + 0x17c) | 0x80000;
        }
        this[300] = (NetAvatar)0x1;
        if (!bVar1) {
          fVar9 = fVar9 * (C_PARASOL_GRAV_REDUCE_MOD + DAT_015f905c * -0.5);
        }
        bVar1 = true;
      }
    }
LAB_00a98b00:
    fVar10 = *(float *)(this + 0x140) + *(float *)(this + 0x14c) * -0.5;
    if (0.0 < fVar10) {
      if (((*(short *)(this + 0x28c) == 0x1450) && (this[0x178] != (NetAvatar)0x0)) &&
         ((this[0x1d1] == (NetAvatar)0x0 && (((byte)this[0x1ba] & 1) == 0)))) {
        if (*(long *)(this + 0x168) == 0) {
          *(uint *)(this + 0x17c) = *(uint *)(this + 0x17c) | 0x80000;
        }
        if (!bVar1) {
          fVar9 = fVar9 * (C_PARASOL_GRAV_REDUCE_MOD + DAT_015f905c * -0.5);
        }
        if (fVar10 <= 0.0) goto LAB_00a98bc4;
        bVar1 = true;
      }
      if ((((((byte)this[0x1be] >> 2 & 1) != 0) && (this[0x178] != (NetAvatar)0x0)) &&
          (this[0x1d1] == (NetAvatar)0x0)) && (!bVar1 && ((byte)this[0x1ba] & 1) == 0)) {
        fVar9 = fVar9 * (C_PARASOL_GRAV_REDUCE_MOD + DAT_015f905c * -0.5);
      }
    }
LAB_00a98bc4:
    lVar7 = GetWorldRenderer();
    lVar7 = World::GetGravityJammerTile(*(World **)(lVar7 + 8));
    if (lVar7 == 0) {
LAB_00a98be8:
                    /* try { // try from 00a98c00 to 00b98c13 has its CatchHandler @ 00a99d5c */
      if ((this_00 == (Tile *)0x0) || (sVar3 = Tile::GetItemID(this_00), sVar3 != 0x1a5c)) {
        lVar7 = GetWorldRenderer();
                    /* try { // try from 00a98c2c to 00b98e27 has its CatchHandler @ 00a98a00 */
        iVar4 = World::GetActiveWeatherType(*(World **)(lVar7 + 8));
        if (iVar4 == 7) {
          fVar9 = fVar9 * (C_MARS_GRAVITY_MOD + DAT_015f907c * -0.5);
        }
        goto LAB_00a98c58;
      }
    }
    else {
      lVar7 = GetWorldRenderer();
      lVar7 = World::GetGravityJammerTile(*(World **)(lVar7 + 8));
      if ((*(byte *)(lVar7 + 8) >> 6 & 1) == 0) goto LAB_00a98be8;
    }
                    /* try { // try from 00a98c18 to 00b98c2b has its CatchHandler @ 00a99d64 */
    fVar9 = fVar9 * (C_MARS_GRAVITY_MOD - DAT_015f907c * 0.5) * 0.5;
  }
LAB_00a98c58:
  if (this[0x1d1] == (NetAvatar)0x0) {
    fVar11 = fVar11 - fVar13 * 0.5;
    if ((this_00 != (Tile *)0x0) && (sVar3 = Tile::GetItemID(this_00), sVar3 == 0x1f10)) {
      fVar11 = C_UNDER_WATER_GRAVITY_MOD - DAT_015f906c * 0.5;
      fVar9 = fVar9 * fVar11;
      fVar11 = fVar11 * (C_MAX_FALLING_SPEED - DAT_015f8f8c * 0.5);
      AvatarRenderData::ActiveSlipperyJumpDown((AvatarRenderData *)(this + 0x308));
    }
  }
  else {
    fVar10 = C_MAX_FALLING_SPEED - DAT_015f8f8c * 0.5;
    fVar11 = C_UNDER_WATER_GRAVITY_MOD - DAT_015f906c * 0.5;
    fVar9 = fVar9 * fVar11;
    fVar11 = fVar11 * fVar10;
    if (this[0x158f] != (NetAvatar)0x0) {
      fVar11 = 0.0;
      fVar9 = 0.0;
    }
    if ((((*(short *)(this + 0x28c) == 0x682) || (*(short *)(this + 0x286) == 0x684)) ||
        (*(short *)(this + 0x286) == 0x18b0)) || (*(short *)(this + 0x28c) == 0x1d5c)) {
      fVar13 = *(float *)(this + 0x14c) * 0.5;
      fVar14 = *(float *)(this + 0x140) - fVar13;
      if (fVar14 <= 0.0) {
        fVar9 = fVar10 * -0.03;
      }
      else {
        fVar9 = fVar10 * -0.8;
        fVar10 = fVar10 * 0.1;
        if (fVar10 < fVar14) {
          *(float *)(this + 0x140) = fVar13 + fVar10;
          *(float *)(this + 0x148) = *(float *)(this + 0x14c) + fVar10;
        }
      }
    }
  }
  this_01 = (BaseApp *)GetBaseApp();
  iVar4 = BaseApp::GetDeltaTick(this_01);
  fVar13 = DAT_015f908c;
  fVar10 = C_ONE_THOUSAND;
  this[0x150] = (NetAvatar)0x1;
  fVar14 = *(float *)(this + 0x14c);
  fVar12 = fVar14 * 0.5;
  fVar13 = (*(float *)(this + 0x140) - fVar12) + fVar9 * ((float)iVar4 / (fVar10 - fVar13 * 0.5));
  fVar10 = fVar12 + fVar13;
  *(float *)(this + 0x148) = fVar14 + fVar13;
  *(float *)(this + 0x140) = fVar10;
  if (fVar11 < fVar10 - fVar12) {
    fVar10 = fVar11 + fVar12;
    *(float *)(this + 0x140) = fVar10;
    *(float *)(this + 0x148) = fVar11 + fVar14;
  }
  if ((fVar9 < 0.0) && (fVar10 - fVar12 < -fVar11)) {
    *(float *)(this + 0x140) = fVar12 - fVar11;
                    /* try { // try from 00a98e28 to 00b9901b has its CatchHandler @ 00a99cbc */
    *(float *)(this + 0x148) = fVar14 - fVar11;
  }
LAB_00a98e2c:
  if (lVar2 != local_78) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
