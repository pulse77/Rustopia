
ulonglong FUN_140c83610(longlong param_1,uint param_2)

{
  int *piVar1;
  byte bVar2;
  longlong lVar3;
  uint *puVar4;
  undefined4 uVar5;
  int iVar6;
  uint uVar7;
  undefined8 uVar8;
  ulonglong uVar9;
  uint uVar10;
  int iVar11;
  uint uVar12;
  uint uVar13;
  ulonglong uVar14;
  
  bVar2 = *(byte *)(param_1 + 8);
  uVar9 = (ulonglong)bVar2;
  if ((bVar2 != 0xf) && ((0x3f < bVar2 || ((0x8011281001044000U >> (uVar9 & 0x3f) & 1) == 0)))) {
    uVar8 = FUN_140991290();
    uVar5 = FUN_140df73c0(uVar8);
    iVar6 = FUN_140df76e0(uVar5);
    uVar13 = iVar6 - *(int *)(param_1 + 0x70);
    uVar12 = uVar13 / 1000;
    uVar8 = FUN_140991290();
    uVar5 = FUN_140df73c0(uVar8);
    uVar9 = FUN_140df76e0(uVar5);
    iVar6 = (uVar12 * 1000 - uVar13) + (int)uVar9;
    if (param_2 != 0) {
      iVar6 = *(int *)(param_1 + 0x70);
      uVar9 = (ulonglong)param_2 * 0x10624dd3 & 0xffffffff;
      uVar12 = param_2 / 1000;
    }
    if ((*(char *)(param_1 + 8) == '=') && (lVar3 = *(longlong *)(param_1 + 200), lVar3 != 0)) {
      if (*(char *)(lVar3 + 0x11) != '\0') {
        return uVar9;
      }
      if (*(char *)(lVar3 + 0x24) != '\0') {
        return uVar9;
      }
      uVar13 = *(uint *)(lVar3 + 4);
      uVar7 = *(uint *)(lVar3 + 0x1c) * uVar12;
      uVar9 = (ulonglong)uVar7;
      if (uVar13 < uVar7) {
        *(int *)(lVar3 + 0x14) = *(int *)(lVar3 + 0x14) + (uVar7 - uVar13) / *(uint *)(lVar3 + 0x1c)
        ;
        *(undefined4 *)(*(longlong *)(param_1 + 200) + 4) = 0;
        lVar3 = *(longlong *)(param_1 + 200);
        uVar9 = (ulonglong)*(uint *)(lVar3 + 0x20);
        if (*(uint *)(lVar3 + 0x20) < *(uint *)(lVar3 + 0x14)) {
          *(undefined1 *)(lVar3 + 0x11) = 1;
        }
      }
      else {
        *(uint *)(lVar3 + 4) = uVar13 - uVar7;
      }
    }
    bVar2 = *(byte *)(param_1 + 8);
    if (bVar2 == 0x1f) {
      puVar4 = *(uint **)(param_1 + 0xc0);
      if (puVar4 != (uint *)0x0) {
        uVar13 = *puVar4;
        uVar7 = 0;
        bVar2 = *(byte *)(param_1 + 9);
        if (uVar12 < uVar13) {
          uVar13 = uVar13 - uVar12;
        }
        else {
          uVar7 = uVar12 - uVar13;
          uVar13 = 0;
        }
        *puVar4 = uVar13;
        uVar13 = *(uint *)(*(longlong *)(param_1 + 0xc0) + 4);
        if (uVar12 < uVar13) {
          iVar11 = uVar13 - uVar12;
          uVar10 = uVar7;
        }
        else {
          iVar11 = 0;
          uVar10 = uVar12 - uVar13;
          if (uVar12 - uVar13 <= uVar7) {
            uVar10 = uVar7;
          }
        }
        *(int *)(*(longlong *)(param_1 + 0xc0) + 4) = iVar11;
        lVar3 = *(longlong *)(param_1 + 0xc0);
        if (*(int *)(lVar3 + 0xc) == 0) {
          uVar9 = 0;
          if ((uVar10 != 0) && (*(uint *)(lVar3 + 0xc) = uVar10, uVar10 < uVar12)) {
            uVar9 = (ulonglong)(uVar12 - uVar10);
            *(int *)(param_1 + 0x7c) = *(int *)(param_1 + 0x7c) + (uVar12 - uVar10);
          }
        }
        else {
          uVar13 = *(int *)(lVar3 + 0xc) + uVar12;
          uVar9 = (ulonglong)uVar13;
          *(uint *)(lVar3 + 0xc) = uVar13;
        }
        if (0x15180 < *(uint *)(*(longlong *)(param_1 + 0xc0) + 0xc)) {
          *(byte *)(param_1 + 9) = *(byte *)(param_1 + 9) | 1;
        }
        if (param_2 == 0) {
          uVar13 = *(int *)(param_1 + 0xc) - uVar12;
          uVar9 = (ulonglong)uVar13;
          *(uint *)(param_1 + 0xc) = uVar13;
          if (0 < (int)uVar13) goto LAB_140c837cc;
        }
        *(undefined1 *)(param_1 + 0x78) = 0;
        *(undefined4 *)(param_1 + 0xc) = 0;
LAB_140c837cc:
        if ((bVar2 & *(byte *)(param_1 + 9) & 1) != 0) {
          *(undefined1 *)(param_1 + 0x78) = 0;
          *(int *)(param_1 + 0x70) = iVar6;
          return uVar9;
        }
        uVar7 = *(uint *)(param_1 + 0x74);
        uVar13 = uVar7 + uVar12;
        *(uint *)(param_1 + 0x74) = uVar13;
        if (0x1a5e00 < uVar13) {
          *(byte *)(param_1 + 9) = *(byte *)(param_1 + 9) | 1;
        }
        if ((*(int *)(*(longlong *)(param_1 + 0xc0) + 0xc) == 0) && (0x1517f < uVar13)) {
          if (uVar7 < 0x15180) {
            uVar12 = uVar13 - 0x15180;
          }
          *(int *)(param_1 + 0x7c) = *(int *)(param_1 + 0x7c) + uVar12;
          if (0x15180 < *(int *)(param_1 + 0x7c)) {
            *(undefined4 *)(param_1 + 0x7c) = 0x15180;
          }
        }
        *(int *)(param_1 + 0x70) = iVar6;
        return (ulonglong)uVar13;
      }
    }
    else if ((bVar2 < 0x33) && ((0x4004008000000U >> ((ulonglong)bVar2 & 0x3f) & 1) != 0)) {
      *(int *)(param_1 + 0x70) = iVar6;
      uVar13 = *(int *)(param_1 + 0x74) - uVar12;
      if (*(uint *)(param_1 + 0x74) < uVar12) {
        uVar13 = 0;
      }
      *(uint *)(param_1 + 0x74) = uVar13;
      return (ulonglong)uVar13;
    }
    piVar1 = (int *)(param_1 + 0x74);
    *piVar1 = *piVar1 + uVar12;
    *(int *)(param_1 + 0x70) = iVar6;
    if (((*piVar1 != 0) && (bVar2 == 0x37)) && (0 < *(int *)(param_1 + 0x7c))) {
      uVar12 = 0;
      uVar14 = *(longlong *)(param_1 + 0xa0) - *(longlong *)(param_1 + 0x98) >> 2;
      if ((uVar14 & 0xfffffffe) != 0) {
        do {
          uVar13 = uVar12 + 1;
          uVar12 = uVar12 + 2;
          piVar1 = (int *)(*(longlong *)(param_1 + 0x98) + (ulonglong)uVar13 * 4);
          uVar13 = *(int *)(param_1 + 0x7c) * *(int *)(param_1 + 0x74);
          uVar9 = (ulonglong)uVar13;
          *piVar1 = *piVar1 + uVar13;
        } while (uVar12 < ((uint)uVar14 & 0xfffffffe));
      }
      *(undefined4 *)(param_1 + 0x74) = 0;
    }
  }
  return uVar9;
}


