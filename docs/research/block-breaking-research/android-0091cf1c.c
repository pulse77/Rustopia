/* ItemInfoManager::ShowElementRarities() */

void __thiscall ItemInfoManager::ShowElementRarities(ItemInfoManager *this)

{
  long lVar1;
  long lVar2;
  uint uVar3;
  uint uVar4;
  uint uVar5;
  uint uVar6;
  ushort uVar7;
  undefined4 *puVar8;
  undefined4 *puVar9;
  undefined4 *puVar10;
  undefined4 *puVar11;
  undefined4 *puVar12;
  ulong uVar13;
  long lVar14;
  undefined4 *puVar15;
  uint uVar16;
  ulong uVar17;
  uint uVar18;
  uint uVar19;
  uint uVar20;
  ulong uVar21;
  size_t sVar22;
  float fVar23;
  undefined4 *local_98;
  undefined4 *local_90;
  undefined4 *local_88;
  undefined4 *local_80;
  undefined4 *local_78;
  undefined4 *local_70;
  undefined4 *local_68;
  
  puVar8 = operator_new(4000);
  puVar9 = operator_new(4000);
  puVar10 = operator_new(4000);
  puVar11 = operator_new(4000);
  local_88 = puVar8 + 1000;
  local_90 = puVar9 + 1000;
  uVar16 = 0;
  local_98 = puVar10 + 1000;
  puVar15 = puVar11 + 1000;
  local_80 = puVar11;
  local_78 = puVar10;
  local_70 = puVar9;
  local_68 = puVar8;
  do {
    if (puVar8 == local_88) {
      sVar22 = (long)puVar8 - (long)local_68;
      uVar17 = (long)sVar22 >> 2;
      uVar21 = 1;
      if (uVar17 != 0) {
        uVar21 = uVar17;
      }
      uVar13 = 0x3fffffffffffffff;
      if (!CARRY8(uVar21,uVar17) && uVar21 + uVar17 >> 0x3e == 0) {
        uVar13 = uVar21 + uVar17;
      }
      if (uVar13 == 0) {
        puVar12 = (undefined4 *)0x0;
      }
      else {
        if (uVar13 >> 0x3e != 0) {
                    /* WARNING: Subroutine does not return */
          FUN_010ec2d4();
        }
        puVar12 = operator_new(uVar13 << 2);
      }
      puVar8 = puVar12 + uVar17;
      *puVar8 = 0;
      if (uVar17 != 0) {
        memmove(puVar12,local_68,sVar22);
      }
      if (local_68 != (undefined4 *)0x0) {
        operator_delete(local_68);
      }
      local_88 = puVar12 + uVar13;
      local_68 = puVar12;
    }
    else {
      *puVar8 = 0;
    }
    if (puVar9 == local_90) {
      sVar22 = (long)puVar9 - (long)local_70;
      uVar17 = (long)sVar22 >> 2;
      uVar21 = 1;
      if (uVar17 != 0) {
        uVar21 = uVar17;
      }
      uVar13 = 0x3fffffffffffffff;
      if (!CARRY8(uVar21,uVar17) && uVar21 + uVar17 >> 0x3e == 0) {
        uVar13 = uVar21 + uVar17;
      }
      if (uVar13 == 0) {
        puVar12 = (undefined4 *)0x0;
      }
      else {
        if (uVar13 >> 0x3e != 0) {
                    /* WARNING: Subroutine does not return */
          FUN_010ec2d4();
        }
        puVar12 = operator_new(uVar13 << 2);
      }
      puVar9 = puVar12 + uVar17;
      *puVar9 = 0;
      if (uVar17 != 0) {
        memmove(puVar12,local_70,sVar22);
      }
      if (local_70 != (undefined4 *)0x0) {
        operator_delete(local_70);
      }
      local_90 = puVar12 + uVar13;
      local_70 = puVar12;
    }
    else {
      *puVar9 = 0;
    }
    if (puVar11 == puVar15) {
      sVar22 = (long)puVar11 - (long)local_80;
      uVar17 = (long)sVar22 >> 2;
      uVar21 = 1;
      if (uVar17 != 0) {
        uVar21 = uVar17;
      }
      uVar13 = 0x3fffffffffffffff;
      if (!CARRY8(uVar21,uVar17) && uVar21 + uVar17 >> 0x3e == 0) {
        uVar13 = uVar21 + uVar17;
      }
      if (uVar13 == 0) {
        puVar12 = (undefined4 *)0x0;
      }
      else {
        if (uVar13 >> 0x3e != 0) {
                    /* WARNING: Subroutine does not return */
          FUN_010ec2d4();
        }
        puVar12 = operator_new(uVar13 << 2);
      }
      puVar11 = puVar12 + uVar17;
      *puVar11 = 0;
      if (uVar17 != 0) {
        memmove(puVar12,local_80,sVar22);
      }
      if (local_80 != (undefined4 *)0x0) {
        operator_delete(local_80);
      }
      puVar15 = puVar12 + uVar13;
      local_80 = puVar12;
    }
    else {
      *puVar11 = 0;
    }
    if (puVar10 == local_98) {
      sVar22 = (long)puVar10 - (long)local_78;
      uVar17 = (long)sVar22 >> 2;
      uVar21 = 1;
      if (uVar17 != 0) {
        uVar21 = uVar17;
      }
      uVar13 = 0x3fffffffffffffff;
      if (!CARRY8(uVar21,uVar17) && uVar21 + uVar17 >> 0x3e == 0) {
        uVar13 = uVar21 + uVar17;
      }
      if (uVar13 == 0) {
        puVar12 = (undefined4 *)0x0;
      }
      else {
        if (uVar13 >> 0x3e != 0) {
                    /* WARNING: Subroutine does not return */
          FUN_010ec2d4();
        }
        puVar12 = operator_new(uVar13 << 2);
      }
      puVar10 = puVar12 + uVar17;
      *puVar10 = 0;
      if (uVar17 != 0) {
        memmove(puVar12,local_78,sVar22);
      }
      if (local_78 != (undefined4 *)0x0) {
        operator_delete(local_78);
      }
      local_98 = puVar12 + uVar13;
      local_78 = puVar12;
    }
    else {
      *puVar10 = 0;
    }
    puVar8 = puVar8 + 1;
    puVar9 = puVar9 + 1;
    puVar11 = puVar11 + 1;
    puVar10 = puVar10 + 1;
    uVar16 = uVar16 + 1;
  } while (uVar16 < 1000);
  lVar1 = *(long *)(this + 8);
  lVar2 = *(long *)(this + 0x10);
  if (lVar2 - lVar1 != 0) {
    uVar21 = 2;
    uVar17 = 0;
    do {
      uVar13 = uVar21;
      switch(*(undefined4 *)(lVar1 + uVar17 * 0x198 + 0xc)) {
      case 0:
        lVar14 = (ulong)*(ushort *)(lVar1 + uVar17 * 0x198 + 0xb0) << 2;
        puVar15 = local_70;
        break;
      case 1:
        lVar14 = (ulong)*(ushort *)(lVar1 + uVar17 * 0x198 + 0xb0) << 2;
        puVar15 = local_68;
        break;
      case 2:
        uVar7 = *(ushort *)(lVar1 + uVar17 * 0x198 + 0xb0);
        local_80[uVar7] = local_80[uVar7] + 1;
        goto switchD_0091d330_default;
      case 3:
        lVar14 = (ulong)*(ushort *)(lVar1 + uVar17 * 0x198 + 0xb0) << 2;
        puVar15 = local_78;
        break;
      default:
        goto switchD_0091d330_default;
      }
      *(int *)((long)puVar15 + lVar14) = *(int *)((long)puVar15 + lVar14) + 1;
switchD_0091d330_default:
      uVar21 = (ulong)((int)uVar13 + 2);
      uVar17 = uVar13;
    } while (uVar13 < (ulong)((lVar2 - lVar1 >> 3) * -0x505050505050505));
  }
  uVar21 = 0;
  uVar16 = 0;
  uVar18 = 0;
  uVar19 = 0;
  uVar20 = 0;
  do {
    uVar3 = local_68[uVar21];
    uVar4 = local_70[uVar21];
    uVar5 = local_78[uVar21];
    uVar6 = local_80[uVar21];
    if (((uVar4 != 0 || uVar3 != 0) || uVar5 != 0) || uVar6 != 0) {
      LogMsg("%d,%d,%d,%d,%d",uVar21 & 0xffffffff,(ulong)uVar3,(ulong)uVar4,(ulong)uVar5,
             (ulong)uVar6);
    }
    uVar16 = uVar3 + uVar16;
    uVar18 = uVar4 + uVar18;
    uVar19 = uVar5 + uVar19;
    uVar20 = uVar6 + uVar20;
    uVar21 = uVar21 + 1;
  } while (uVar21 < 1000);
  fVar23 = (float)(int)(uVar19 + uVar20 + uVar18 + uVar16);
  LogMsg("TOTAL: F%d E%d W%d A%d T%d - F%0.1f%%&E%0.1f%%&W%0.1f%%&A%0.1f%%",
         (double)(((float)(int)uVar16 * 100.0) / fVar23),
         (double)(((float)(int)uVar18 * 100.0) / fVar23),
         (double)(((float)(int)uVar19 * 100.0) / fVar23),
         (double)(((float)(int)uVar20 * 100.0) / fVar23),(ulong)uVar16,(ulong)uVar18,(ulong)uVar19,
         (ulong)uVar20);
  if (local_78 != (undefined4 *)0x0) {
    operator_delete(local_78);
  }
  if (local_80 != (undefined4 *)0x0) {
    operator_delete(local_80);
  }
  if (local_70 != (undefined4 *)0x0) {
    operator_delete(local_70);
  }
  if (local_68 == (undefined4 *)0x0) {
    return;
  }
  operator_delete(local_68);
  return;
}
