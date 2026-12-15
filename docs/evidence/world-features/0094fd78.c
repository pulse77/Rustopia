/* WorldTileMap::ChooseVisual_Flag(int, int, int) */

undefined4 __thiscall
WorldTileMap::ChooseVisual_Flag(WorldTileMap *this,int param_1,int param_2,int param_3)

{
  uint uVar1;
  uint uVar2;
  long lVar3;
  bool bVar4;
  uint uVar5;
  bool bVar6;
  byte bVar7;
  byte bVar8;
  byte bVar9;
  bool bVar10;
  bool bVar11;
  bool bVar12;
  bool bVar13;
  bool bVar14;
  bool bVar15;
  bool bVar16;
  bool bVar17;
  int iVar18;
  undefined4 uVar19;
  undefined4 uVar20;

  uVar1 = param_1 + 1;
  if ((int)(uVar1 | param_2) < 0) {
LAB_0094fdc4:
    bVar10 = param_3 == 0x400;
  }
  else {
    iVar18 = (int)*(undefined8 *)(this + 8);
                    /* catch() { ... } // from try @ 0094fd20 with catch @ 0094fdac */
    if (((iVar18 <= (int)uVar1) || ((int)((ulong)*(undefined8 *)(this + 8) >> 0x20) <= param_2)) ||
       (lVar3 = *(long *)(this + 0x18) + (long)(int)(uVar1 + iVar18 * param_2) * 0x80, lVar3 == 0))
    goto LAB_0094fdc4;
                    /* catch() { ... } // from try @ 0094fd28 with catch @ 0094fdb8 */
    bVar10 = ((uint)*(ushort *)(lVar3 + 8) & param_3) != 0;
  }
  uVar2 = param_2 + 1;
  if ((int)(uVar2 | uVar1) < 0) {
LAB_0094fe18:
    bVar11 = param_3 == 0x400;
  }
  else {
    iVar18 = (int)*(undefined8 *)(this + 8);
    if (((iVar18 <= (int)uVar1) || ((int)((ulong)*(undefined8 *)(this + 8) >> 0x20) <= (int)uVar2))
       || (lVar3 = *(long *)(this + 0x18) + (long)(int)(uVar1 + iVar18 * uVar2) * 0x80, lVar3 == 0))
    goto LAB_0094fe18;
    bVar11 = ((uint)*(ushort *)(lVar3 + 8) & param_3) != 0;
  }
  if ((int)(uVar2 | param_1) < 0) {
LAB_0094fe68:
    bVar12 = param_3 == 0x400;
  }
  else {
    iVar18 = (int)*(undefined8 *)(this + 8);
    if (((iVar18 <= param_1) || ((int)((ulong)*(undefined8 *)(this + 8) >> 0x20) <= (int)uVar2)) ||
       (lVar3 = *(long *)(this + 0x18) + (long)(int)(param_1 + iVar18 * uVar2) * 0x80, lVar3 == 0))
    goto LAB_0094fe68;
    bVar12 = ((uint)*(ushort *)(lVar3 + 8) & param_3) != 0;
  }
  uVar5 = param_1 - 1;
  if ((int)(uVar2 | uVar5) < 0) {
LAB_0094febc:
    bVar13 = param_3 == 0x400;
  }
  else {
                    /* catch() { ... } // from try @ 0094fee4 with catch @ 0094fe80 */
    iVar18 = (int)*(undefined8 *)(this + 8);
    if (((iVar18 < param_1) || ((int)((ulong)*(undefined8 *)(this + 8) >> 0x20) <= (int)uVar2)) ||
       (lVar3 = *(long *)(this + 0x18) + (long)(int)(uVar5 + iVar18 * uVar2) * 0x80, lVar3 == 0))
    goto LAB_0094febc;
    bVar13 = ((uint)*(ushort *)(lVar3 + 8) & param_3) != 0;
  }
  if ((int)(uVar5 | param_2) < 0) {
LAB_0094ff0c:
    bVar14 = param_3 == 0x400;
  }
  else {
                    /* try { // try from 0094fed0 to 00a4fee3 has its CatchHandler @ 0094ff7c */
    iVar18 = (int)*(undefined8 *)(this + 8);
                    /* try { // try from 0094fee4 to 00a4ffeb has its CatchHandler @ 0094fe80 */
    if (((iVar18 < param_1) || ((int)((ulong)*(undefined8 *)(this + 8) >> 0x20) <= param_2)) ||
       (lVar3 = *(long *)(this + 0x18) + (long)(int)(uVar5 + iVar18 * param_2) * 0x80, lVar3 == 0))
    goto LAB_0094ff0c;
    bVar14 = ((uint)*(ushort *)(lVar3 + 8) & param_3) != 0;
  }
  uVar2 = param_2 - 1;
  if ((int)(uVar2 | uVar5) < 0) {
LAB_0094ff60:
    bVar15 = param_3 == 0x400;
  }
  else {
    iVar18 = (int)*(undefined8 *)(this + 8);
    if (((iVar18 < param_1) || ((int)((ulong)*(undefined8 *)(this + 8) >> 0x20) < param_2)) ||
       (lVar3 = *(long *)(this + 0x18) + (long)(int)(uVar5 + iVar18 * uVar2) * 0x80, lVar3 == 0))
    goto LAB_0094ff60;
    bVar15 = ((uint)*(ushort *)(lVar3 + 8) & param_3) != 0;
  }
  if ((int)(uVar2 | param_1) < 0) {
LAB_0094ffb0:
    bVar16 = param_3 == 0x400;
  }
  else {
    iVar18 = (int)*(undefined8 *)(this + 8);
                    /* catch() { ... } // from try @ 0094fed0 with catch @ 0094ff7c */
    if (((iVar18 <= param_1) || ((int)((ulong)*(undefined8 *)(this + 8) >> 0x20) < param_2)) ||
       (lVar3 = *(long *)(this + 0x18) + (long)(int)(param_1 + iVar18 * uVar2) * 0x80, lVar3 == 0))
    goto LAB_0094ffb0;
    bVar16 = ((uint)*(ushort *)(lVar3 + 8) & param_3) != 0;
  }
  if (-1 < (int)(uVar2 | uVar1)) {
    iVar18 = (int)*(undefined8 *)(this + 8);
    if ((((int)uVar1 < iVar18) && (param_2 <= (int)((ulong)*(undefined8 *)(this + 8) >> 0x20))) &&
       (lVar3 = *(long *)(this + 0x18) + (long)(int)(uVar1 + iVar18 * uVar2) * 0x80, lVar3 != 0)) {
      bVar17 = ((uint)*(ushort *)(lVar3 + 8) & param_3) != 0;
      goto LAB_00950008;
    }
  }
  bVar17 = param_3 == 0x400;
LAB_00950008:
  bVar8 = bVar10 ^ 1;
  bVar7 = bVar12 ^ 1;
  bVar9 = bVar14 ^ 1;
  bVar4 = (bool)(bVar8 | bVar7);
  bVar6 = (bool)(bVar16 ^ 1);
  if (((bool)(bVar4 | bVar9)) || (bVar6)) {
    if (!(bool)(bVar4 | bVar9)) {
      if ((bool)(bVar11 & bVar13)) {
        return 1;
      }
      uVar19 = 0x26;
      if (!bVar13) {
        uVar19 = 0x27;
      }
      uVar20 = 0x25;
      if (!bVar11) {
        uVar20 = uVar19;
      }
      return uVar20;
    }
    if ((bool)(bVar8 | bVar9 | bVar6)) {
      if (!(bool)(bVar4 | bVar6)) {
        if ((bool)(bVar11 & bVar17)) {
          return 3;
        }
        uVar19 = 0x20;
        if (!bVar17) {
          uVar19 = 0x21;
        }
        uVar20 = 0x1f;
        if (!bVar11) {
          uVar20 = uVar19;
        }
        return uVar20;
      }
      if ((bool)(bVar7 | bVar9 | bVar6)) {
        if (bVar4) {
          if (!(bool)(bVar8 | bVar9)) {
            return 0x1c;
          }
          if ((bool)(bVar8 | bVar6)) {
            if ((bool)(bVar7 | bVar9)) {
              if (!(bool)(bVar7 | bVar6)) {
                return 9;
              }
              if ((bool)(bVar9 | bVar6)) {
                uVar19 = 0x1d;
                if (!bVar10) {
                  uVar19 = 10;
                }
                if ((bool)(bVar10 | bVar12)) {
                  return uVar19;
                }
                uVar19 = 0xb;
                if (!bVar16) {
                  uVar19 = 0xc;
                }
                bVar14 = !bVar14;
                uVar20 = 0x1e;
              }
              else {
                bVar14 = !bVar15;
                uVar19 = 0x2c;
                uVar20 = 8;
              }
            }
            else {
              bVar14 = !bVar13;
              uVar19 = 0x2e;
              uVar20 = 6;
            }
          }
          else {
            bVar14 = !bVar17;
            uVar19 = 0x2b;
            uVar20 = 7;
          }
        }
        else {
          bVar14 = !bVar11;
          uVar19 = 0x2d;
          uVar20 = 5;
        }
      }
      else {
        if ((bool)(bVar13 & bVar15)) {
          return 4;
        }
        uVar19 = 0x23;
        if (!bVar15) {
          uVar19 = 0x24;
        }
        bVar14 = !bVar13;
        uVar20 = 0x22;
      }
    }
    else {
      if ((bool)(bVar15 & bVar17)) {
        return 2;
      }
      uVar19 = 0x29;
      if (!bVar15) {
        uVar19 = 0x2a;
      }
      bVar14 = !bVar17;
      uVar20 = 0x28;
    }
    if (bVar14) {
      uVar20 = uVar19;
    }
  }
  else {
    bVar10 = (bool)(bVar11 & bVar13 & bVar15);
    uVar20 = 0;
    if (!(bool)(bVar10 & bVar17)) {
      uVar20 = 0xe;
    }
    if (!bVar10) {
      bVar7 = bVar17 ^ 1;
      if (!(bool)(bVar11 ^ 1U | bVar13 ^ 1U | bVar7)) {
        return 0xd;
      }
      if (!(bool)(bVar11 ^ 1U | bVar15 ^ 1U | bVar7)) {
        return 0xf;
      }
      uVar20 = 0x10;
      if (!(bool)(bVar13 & bVar15 & bVar17)) {
        uVar20 = 0x11;
      }
      if (!(bool)(bVar11 & bVar13) && !(bool)(bVar13 & bVar15 & bVar17)) {
        uVar20 = 0x14;
      }
      if (!(bool)(bVar13 & (bVar11 | bVar15))) {
        if (!(bool)(bVar15 ^ 1U | bVar7)) {
          return 0x12;
        }
        uVar20 = 0x13;
        if (!(bool)(bVar11 & bVar17)) {
          uVar20 = 0x16;
        }
        if ((!(bool)(bVar11 & bVar15)) && (!(bool)(bVar11 & bVar17))) {
          uVar20 = 0x15;
          if (!(bool)(bVar13 & bVar17)) {
            uVar20 = 0x1a;
          }
          if (!bVar11 && !(bool)(bVar13 & bVar17)) {
            uVar20 = 0x19;
          }
          if (!bVar11 && !bVar13) {
            uVar19 = 0x18;
            if (!bVar17) {
              uVar19 = 0x1b;
            }
            uVar20 = 0x17;
            if (!bVar15) {
              uVar20 = uVar19;
            }
            return uVar20;
          }
        }
      }
    }
  }
  return uVar20;
}
