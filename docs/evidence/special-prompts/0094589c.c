/* TileExtra::FinalizeGrowth(unsigned int) */

void __thiscall TileExtra::FinalizeGrowth(TileExtra *this,uint param_1)

{
  int iVar1;
  uint uVar2;
  uint uVar3;
  uint uVar4;
  ushort uVar5;
  BaseApp *pBVar6;
  bool bVar7;
  int iVar8;
  uint uVar9;
  ulong uVar10;
  uint uVar11;
  long lVar12;
  uint uVar13;
  ulong uVar14;
  uint *puVar15;
  uint uVar16;

  if (((byte)this[8] < 0x40) && ((1L << ((ulong)(byte)this[8] & 0x3f) & 0x801128100104c000U) != 0))
  {
    return;
  }
  pBVar6 = (BaseApp *)GetBaseApp();
  BaseApp::GetActiveTimingSystem(pBVar6);
  iVar8 = GetTick();
  uVar11 = iVar8 - *(int *)(this + 0x28);
  pBVar6 = (BaseApp *)GetBaseApp();
  BaseApp::GetActiveTimingSystem(pBVar6);
  iVar8 = GetTick();
  if (param_1 == 0) {
    iVar8 = iVar8 - uVar11 % 1000;
  }
  else {
    iVar8 = *(int *)(this + 0x28);
    uVar11 = param_1;
  }
  uVar4 = *(uint *)(this + 8);
  uVar5 = *(ushort *)(this + 8);
  uVar13 = uVar4 & 0xff;
  uVar9 = uVar11 / 1000;
  if (uVar13 != 0x1f) {
    if ((uVar13 == 0x3d) && (lVar12 = *(long *)(this + 0x80), lVar12 != 0)) {
      if (*(char *)(lVar12 + 0x11) != '\0') {
        return;
      }
      if (*(char *)(lVar12 + 0x24) != '\0') {
        return;
      }
      uVar11 = *(uint *)(lVar12 + 0x1c);
      uVar13 = *(uint *)(lVar12 + 4);
      uVar4 = uVar11 * uVar9;
      if (uVar13 < uVar4) {
        uVar16 = 0;
        if (uVar11 != 0) {
          uVar16 = (uVar4 - uVar13) / uVar11;
        }
        *(undefined4 *)(lVar12 + 4) = 0;
        uVar16 = *(int *)(lVar12 + 0x14) + uVar16;
        *(uint *)(lVar12 + 0x14) = uVar16;
        if (*(uint *)(lVar12 + 0x20) < uVar16) {
          *(undefined1 *)(lVar12 + 0x11) = 1;
        }
      }
      else {
        *(uint *)(lVar12 + 4) = uVar13 - uVar4;
      }
    }
LAB_00945afc:
    uVar11 = uVar5 & 0xff;
    if ((uVar11 < 0x33) && ((1L << ((ulong)uVar11 & 0x3f) & 0x4004008000000U) != 0)) {
      iVar1 = 0;
      if (uVar9 <= *(uint *)(this + 0x2c)) {
        iVar1 = *(uint *)(this + 0x2c) - uVar9;
      }
      *(int *)(this + 0x28) = iVar8;
      *(int *)(this + 0x2c) = iVar1;
    }
    else {
      iVar1 = *(int *)(this + 0x2c) + uVar9;
      *(int *)(this + 0x28) = iVar8;
      *(int *)(this + 0x2c) = iVar1;
      if ((iVar1 != 0) && (((uVar5 & 0xff) == 0x37 && (0 < *(int *)(this + 0x34))))) {
        lVar12 = *(long *)(this + 0x50);
        if (*(long *)(this + 0x58) - lVar12 != 0) {
          uVar10 = *(long *)(this + 0x58) - lVar12 >> 2;
          *(int *)(lVar12 + 4) = *(int *)(lVar12 + 4) + *(int *)(this + 0x34) * iVar1;
          if (2 < uVar10) {
            uVar11 = 3;
            do {
              uVar14 = (ulong)uVar11;
              uVar13 = uVar11 + 1;
              uVar11 = uVar11 + 2;
              *(int *)(lVar12 + uVar14 * 4) =
                   *(int *)(lVar12 + uVar14 * 4) + *(int *)(this + 0x34) * *(int *)(this + 0x2c);
            } while (uVar13 < uVar10);
          }
        }
        *(undefined4 *)(this + 0x2c) = 0;
      }
    }
    return;
  }
  puVar15 = *(uint **)(this + 0x78);
  if (puVar15 == (uint *)0x0) goto LAB_00945afc;
  uVar16 = *puVar15;
  uVar3 = puVar15[1];
  iVar1 = *(int *)(this + 0xc);
  uVar11 = uVar11 / 1000;
  uVar13 = uVar16 - uVar11;
  bVar7 = uVar13 == 0;
  if (uVar16 < uVar11 || bVar7) {
    uVar13 = 0;
  }
  uVar2 = 0;
  if (uVar16 < uVar11 || bVar7) {
    uVar2 = uVar11 - uVar16;
  }
  uVar16 = uVar3 - uVar11;
  *puVar15 = uVar13;
  uVar13 = uVar2;
  if (uVar3 < uVar11 || uVar16 == 0) {
    uVar16 = 0;
    uVar13 = uVar11 - uVar3;
    if (uVar11 - uVar3 <= uVar2) {
      uVar13 = uVar2;
    }
  }
  puVar15[1] = uVar16;
  if (puVar15[3] == 0) {
    if (uVar13 == 0) {
      uVar13 = 0;
      uVar11 = (uint)(uVar5 >> 8);
      goto LAB_00945a60;
    }
    puVar15[3] = uVar13;
    if (uVar13 <= uVar9 && uVar9 - uVar13 != 0) {
      *(uint *)(this + 0x34) = (uVar9 - uVar13) + *(int *)(this + 0x34);
    }
  }
  else {
    uVar13 = puVar15[3] + uVar9;
    puVar15[3] = uVar13;
  }
  uVar11 = (uint)(uVar5 >> 8);
  if (0x15180 < uVar13) {
    uVar11 = uVar11 | 1;
    this[9] = SUB41(uVar11,0);
  }
LAB_00945a60:
  if ((param_1 != 0) || (*(uint *)(this + 0xc) = iVar1 - uVar9, (int)(iVar1 - uVar9) < 1)) {
    *(undefined4 *)(this + 0xc) = 0;
    this[0x30] = (TileExtra)0x0;
  }
  if ((uVar11 & uVar4 >> 8 & 1) == 0) {
    uVar16 = *(uint *)(this + 0x2c);
    uVar4 = uVar16 + uVar9;
    *(uint *)(this + 0x2c) = uVar4;
    if (0x1a5e00 < uVar4) {
      this[9] = (TileExtra)((byte)uVar11 | 1);
    }
    if ((uVar13 == 0) && (0x1517f < uVar4)) {
      if (uVar16 < 0x15180) {
        uVar9 = uVar4 - 0x15180;
      }
      iVar1 = 0x15180;
      if ((int)(*(int *)(this + 0x34) + uVar9) < 0x15181) {
        iVar1 = *(int *)(this + 0x34) + uVar9;
      }
      *(int *)(this + 0x34) = iVar1;
      *(int *)(this + 0x28) = iVar8;
      return;
    }
  }
  else {
    this[0x30] = (TileExtra)0x0;
  }
  *(int *)(this + 0x28) = iVar8;
  return;
}
