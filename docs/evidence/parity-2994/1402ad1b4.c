
void FUN_1402ad1b4(longlong param_1,longlong *param_2)

{
  undefined4 uVar1;
  undefined4 uVar2;
  ushort uVar3;
  int iVar4;
  longlong lVar5;
  char cVar6;
  int iVar7;
  int iVar8;
  uint uVar9;
  undefined8 uVar10;
  ulonglong uVar11;
  ulonglong uVar12;
  ulonglong uVar13;
  undefined4 *puVar14;
  longlong lVar15;
  uint uVar16;
  uint uVar17;
  longlong *plVar18;
  ulonglong uVar19;
  undefined1 local_res8 [8];
  longlong *local_res10;
  float local_88;
  float local_84;
  undefined4 local_78;
  undefined4 local_74;
  undefined4 local_68;
  undefined4 local_64;
  
  uVar19 = 0;
  uVar17 = 0;
  DAT_14050be8c = DAT_14050be8c + ((0x1d - (int)DAT_14050be90) - (int)DAT_14050be88);
  if (DAT_14050be90 < 132.132) {
    DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
  }
  *(undefined1 *)(param_1 + 0x23a8) = 0;
  uVar12 = uVar19;
  uVar11 = uVar19;
  local_res10 = param_2;
  if (*(int *)(param_1 + 0xc0) != 0x22) goto LAB_1402ad314;
  uVar17 = *(uint *)(*(longlong *)(param_1 + 0xb8) + 0x108);
  uVar10 = FUN_1400a20d8();
  uVar11 = FUN_140278860(uVar10,uVar17);
  uVar10 = FUN_1400a6ea0();
  uVar12 = FUN_1402a5bcc(uVar10,uVar17 & 0xffff,0);
  iVar4 = *(int *)(uVar11 + 100);
  if ((iVar4 - 3U & 0xfffffffa) == 0) {
    if (iVar4 == 4) {
LAB_1402ad2a2:
      uVar19 = 3;
    }
    else {
      uVar19 = 1;
    }
  }
  else if ((iVar4 == 4) || (iVar4 == 9)) goto LAB_1402ad2a2;
  if (*(int *)(uVar11 + 0x58) == 4) {
    if ((iVar4 - 3U < 2) || (iVar4 - 7U < 3)) {
      uVar9 = *(uint *)(uVar11 + 0x10c);
      iVar4 = *(int *)(uVar12 + 0x80);
      uVar13 = FUN_140008a88(0);
      uVar9 = ((uint)((uVar13 & 0xffffffff) / (ulonglong)uVar9) & 1) * iVar4;
    }
    else {
      uVar9 = *(uint *)(uVar11 + 0x10c);
      if (iVar4 == 5) {
        iVar4 = *(int *)(uVar12 + 0x80);
        uVar13 = FUN_140008a88(0);
        uVar19 = (ulonglong)
                 ((int)uVar19 + ((uint)((uVar13 & 0xffffffff) / (ulonglong)uVar9) & 1) * iVar4 * 2);
        goto LAB_1402ad314;
      }
      uVar13 = FUN_140008a88(0);
      uVar9 = (uint)((uVar13 & 0xffffffff) / (ulonglong)uVar9) & 1;
    }
    uVar19 = (ulonglong)((int)uVar19 + uVar9);
  }
LAB_1402ad314:
  plVar18 = (longlong *)*param_2;
  if (plVar18 != (longlong *)param_2[1]) {
    do {
      DAT_14050be90 = DAT_14050be90 + 7.0;
      lVar5 = *plVar18;
      DAT_14050be8c = DAT_14050be8c + 0x60;
      local_88 = (float)*(byte *)(lVar5 + 10) * 32.0;
      local_84 = (float)*(byte *)(lVar5 + 0xb) * 32.0;
      uVar10 = FUN_1401b4b80();
      puVar14 = (undefined4 *)FUN_1402a6e80(uVar10,local_res8,&local_88);
      uVar3 = *(ushort *)(lVar5 + 6);
      uVar1 = *puVar14;
      uVar2 = puVar14[1];
      if (((uVar3 == 0) ||
          (lVar15 = FUN_1400a20d8(),
          (*(ushort *)((ulonglong)uVar3 * 0x378 + 0x72 + *(longlong *)(lVar15 + 8)) >> 0xd & 1) != 0
          )) || ((*(int *)(param_1 + 0x1960) == 0 &&
                 ((uVar3 = *(ushort *)(lVar5 + 6), lVar15 = FUN_1400a20d8(),
                  *(int *)((ulonglong)uVar3 * 0x378 + 4 + *(longlong *)(lVar15 + 8)) == 0x1c &&
                  (cVar6 = FUN_1402bfc3c(param_1), cVar6 == '\0')))))) {
        if (uVar17 != 0) {
          DAT_14050be8c = DAT_14050be8c + 0x34;
          iVar7 = (int)uVar19;
          iVar4 = *(int *)(uVar11 + 100);
          if ((iVar4 == 2) || (iVar4 == 5)) {
            uVar16 = iVar7 >> 0x1f & 7;
            uVar9 = iVar7 + uVar16;
            iVar7 = ((uVar9 & 7) - uVar16) +
                    ((uint)*(byte *)(uVar11 + 0x61) + ((int)uVar9 >> 3)) * *(int *)(uVar12 + 0x80);
LAB_1402ad4f6:
            uVar13 = (ulonglong)((uint)*(byte *)(uVar11 + 0x60) + iVar7);
          }
          else {
            if ((((iVar4 == 3) || (iVar4 == 8)) || (iVar4 == 7)) ||
               (((iVar4 == 4 || (iVar4 == 9)) || (iVar4 == 1)))) {
              iVar7 = (uint)*(byte *)(uVar11 + 0x61) * *(int *)(uVar12 + 0x80) + iVar7;
              goto LAB_1402ad4f6;
            }
            uVar13 = uVar19;
            if (iVar4 == 6) {
              iVar4 = *(int *)(uVar12 + 0x80);
              iVar8 = FUN_1402c1318(*(undefined2 *)(lVar5 + 0xc),4,uVar19);
              uVar13 = (ulonglong)
                       ((uint)*(byte *)(uVar11 + 0x60) +
                        iVar8 + (uint)*(byte *)(uVar11 + 0x61) * iVar4 + iVar7);
            }
          }
          *(undefined1 *)(param_1 + 0x23a8) = 1;
          local_68 = uVar1;
          local_64 = uVar2;
          FUN_1402aed48(param_1,uVar17 & 0xffff,uVar13,&local_68,0,0,1,0);
          *(undefined1 *)(param_1 + 0x23a8) = 0;
        }
      }
      else {
        local_78 = uVar1;
        local_74 = uVar2;
        FUN_1402aed48(param_1,*(undefined2 *)(lVar5 + 6),*(undefined2 *)(lVar5 + 0x10),&local_78,0,
                      lVar5,1,0);
        DAT_14050be90 = DAT_14050be90 + 268798.0;
      }
      plVar18 = plVar18 + 1;
    } while (plVar18 != (longlong *)local_res10[1]);
  }
  return;
}

