
/* Tile::ApplyDamage(int) */

void __thiscall Tile::ApplyDamage(Tile *this,int param_1)

{
  ushort uVar1;
  short sVar2;
  bool bVar3;
  uint uVar4;
  int iVar5;
  uint uVar6;
  int iVar7;
  BaseApp *pBVar8;
  ItemInfoManager *this_00;
  int *piVar9;
  long lVar10;
  WorldRenderer *this_01;
  ulong uVar11;
  
  uVar6 = *(uint *)(this + 0x34);
  iVar7 = 1;
  if (*(short *)(this + 4) != 0x2ce) {
    iVar7 = param_1;
  }
  pBVar8 = (BaseApp *)GetBaseApp();
  BaseApp::GetActiveTimingSystem(pBVar8);
  uVar4 = GetTick();
  if (uVar6 < uVar4) {
    bVar3 = true;
    this[0x30] = (Tile)0x0;
    *(undefined4 *)(this + 0x34) = 0;
  }
  else {
    bVar3 = this[0x30] == (Tile)0x0;
  }
  this_00 = (ItemInfoManager *)GetItemInfoManager();
  uVar4 = *(uint *)(this + 4);
  uVar6 = uVar4 >> 0x10;
  if ((uVar4 & 0xffff) != 0) {
    uVar6 = uVar4;
  }
  piVar9 = (int *)ItemInfoManager::GetItemByIDSafe(this_00,uVar6 & 0xffff);
  if (piVar9 == (int *)0x0) {
    return;
  }
  uVar6 = (uint)(byte)this[0x30] + iVar7;
  if ((int)(uint)*(byte *)(piVar9 + 0x10) <= (int)uVar6) {
    uVar6 = (uint)*(byte *)(piVar9 + 0x10);
  }
  this[0x30] = SUB41(uVar6,0);
  pBVar8 = (BaseApp *)GetBaseApp();
  BaseApp::GetActiveTimingSystem(pBVar8);
  iVar5 = GetTick();
  uVar1 = *(ushort *)(this + 4);
  uVar6 = (uint)uVar1;
  *(int *)(this + 0x34) = iVar5 + piVar9[0x22] * 1000;
  if (uVar1 == 0) goto LAB_0093cb78;
                    /* try { // try from 0093c994 to 00a3ca0f has its CatchHandler @ 0093cb34 */
  if ((piVar9[1] == 0x7a) || (piVar9[1] == 0xc)) {
    if (uVar1 != 0x774) {
      if (((uVar1 == 0x1314) || (uVar1 == 0xe20)) && (iVar7 < (int)(uint)(byte)this[0x30])) {
        return;
      }
      lVar10 = GetWorldRenderer();
      if (lVar10 == 0) {
LAB_0093c9ec:
        uVar4 = (uint)*(ushort *)(this + 4);
        uVar6 = uVar4;
      }
      else {
        this_01 = (WorldRenderer *)GetWorldRenderer();
        uVar11 = WorldRenderer::IsDisguised(this_01,this);
        if (((uVar11 & 1) == 0) || (*(short *)(this + 4) != 0)) goto LAB_0093c9ec;
        uVar4 = *(uint *)(this + 0x74);
        uVar6 = 0;
      }
      if ((bool)(bVar3 | (uVar4 & 0xffff) != 0x1380)) {
                    /* try { // try from 0093ca10 to 00a3cb8f has its CatchHandler @ 0093c6c0 */
        uVar1 = *(ushort *)(this + 8);
        *(ushort *)(this + 8) = uVar1 ^ 0x40;
        *(ushort *)(this + 0x4a) = (short)uVar6 + (uVar1 ^ 0x40) + g_soffset;
      }
      goto LAB_0093ca34;
    }
    uVar6 = 0x774;
  }
  else {
LAB_0093ca34:
    if (uVar6 == 0xeb8) {
      uVar1 = *(ushort *)(this + 8);
      uVar6 = 0xeb8;
      *(ushort *)(this + 8) = uVar1 ^ 0x40;
      *(ushort *)(this + 0x4a) = (uVar1 ^ 0x40) + g_soffset + 0xeb8;
    }
  }
  uVar4 = piVar9[1];
  if ((uVar4 - 0x1f < 2) || (uVar4 == 0x27)) {
LAB_0093caa0:
    uVar6 = IsAdventureItem(uVar6);
    if ((uVar6 & 1) == 0) {
      uVar1 = *(ushort *)(this + 8);
      *(ushort *)(this + 8) = uVar1 ^ 0x40;
      *(ushort *)(this + 0x4a) = *(short *)(this + 4) + (uVar1 ^ 0x40) + g_soffset;
    }
LAB_0093cad4:
    uVar4 = piVar9[1];
  }
  else if (uVar4 == 0x2d) {
    if ((uVar6 != 0xebc) && (uVar6 != 0x1268)) goto LAB_0093caa0;
    goto LAB_0093cad4;
  }
  if ((uVar4 < 0x27) && ((1L << ((ulong)uVar4 & 0x3f) & 0x5000000800U) != 0)) {
    uVar6 = *(uint *)(this + 0x3c);
    pBVar8 = (BaseApp *)GetBaseApp();
    BaseApp::GetActiveTimingSystem(pBVar8);
    uVar4 = GetTick();
    if (uVar6 <= uVar4) {
      uVar1 = *(ushort *)(this + 8);
      *(ushort *)(this + 8) = uVar1 ^ 0x40;
                    /* catch() { ... } // from try @ 0093c994 with catch @ 0093cb34 */
      *(ushort *)(this + 0x4a) = *(short *)(this + 4) + (uVar1 ^ 0x40) + g_soffset;
      pBVar8 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar8);
      iVar7 = GetTick();
      *(int *)(this + 0x3c) = piVar9[0x31] + iVar7;
      if (*piVar9 == 0x147e) {
        iVar7 = Random(5000);
        *(int *)(this + 0x3c) = *(int *)(this + 0x3c) + iVar7;
      }
    }
  }
LAB_0093cb78:
  if (*(short *)(this + 6) != 0) {
    lVar10 = GetItemInfoManager();
                    /* catch() { ... } // from try @ 0093c758 with catch @ 0093cb84
                       catch() { ... } // from try @ 0093c8b4 with catch @ 0093cb84 */
    iVar7 = *(int *)(*(long *)(lVar10 + 8) + (ulong)*(ushort *)(this + 6) * 0x198 + 4);
    if (iVar7 == 0x16) {
      if (*(int *)(*(long *)(lVar10 + 8) + (ulong)*(ushort *)(this + 6) * 0x198 + 0x34) != 5) {
        return;
      }
      uVar1 = *(ushort *)(this + 8);
      if ((uVar1 >> 8 & 1) == 0) {
        return;
      }
      sVar2 = *(short *)(this + 4);
    }
    else {
      if (iVar7 != 0x17) {
        return;
      }
      uVar1 = *(ushort *)(this + 8);
      sVar2 = *(short *)(this + 4);
    }
    *(ushort *)(this + 8) = uVar1 ^ 0x100;
    *(ushort *)(this + 0x4a) = sVar2 + (uVar1 ^ 0x100) + g_soffset;
  }
  return;
}


