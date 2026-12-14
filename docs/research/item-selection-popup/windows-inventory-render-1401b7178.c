void FUN_1401b7178(longlong param_1,int *param_2)

{
  int iVar1;
  bool bVar2;
  undefined4 uVar3;
  longlong lVar4;
  longlong lVar5;
  short *psVar6;
  longlong lVar7;
  ulonglong uVar8;
  byte bVar9;
  byte bVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  float fVar14;
  float fVar15;
  float local_res10;
  float fStackX_14;
  float local_c8;
  float local_c4;
  float local_b8;
  float local_b4;

  uVar8 = 0;
  if (*param_2 == 0) {
    *param_2 = 3;
    param_2[4] = 0;
    param_2[5] = 0;
    if (*(longlong *)(param_2 + 0x10) != 0) {
      FUN_14000b018();
    }
  }
  fVar14 = 0.0;
  fVar15 = 0.0;
  DAT_14040b3a4 = DAT_14040b3a4 + 1;
  lVar7 = *(longlong *)(param_1 + 0xe8) - *(longlong *)(param_1 + 0xe0);
  fVar13 = (float)param_2[4] + **(float **)(param_1 + 0xd8) + DAT_14040b500;
  fVar11 = (float)param_2[5] + (*(float **)(param_1 + 0xd8))[1] + DAT_14040b500;
  bVar2 = false;
  lVar4 = lVar7 >> 0x3f;
  local_res10 = fVar13;
  fStackX_14 = fVar11;
  if (lVar7 / 0xc + lVar4 != lVar4) {
    do {
      bVar10 = 0;
      if (((int)uVar8 != 0) && ((int)(uVar8 % (ulonglong)*(uint *)(param_1 + 0x100)) == 0)) {
        fVar11 = fVar11 + DAT_14040b504 + DAT_14040b500;
        fVar12 = (float)FUN_14008fc78();
        local_res10 = fVar13;
        fStackX_14 = fVar11;
        if (fVar12 < fVar11) break;
      }
      iVar1 = *(int *)(*(longlong *)(param_1 + 0xe0) + uVar8 * 0xc);
      lVar4 = FUN_1400a20d8();
      lVar4 = (longlong)iVar1 * 0x378 + *(longlong *)(lVar4 + 8);
      if ((*(int *)(*(longlong *)(param_1 + 0xe0) + uVar8 * 0xc) == *(int *)(param_1 + 0x104)) &&
         (lVar7 = FUN_1400a6e70(), *(int *)(lVar7 + 0x114) == 0)) {
        bVar2 = true;
        fVar14 = local_res10;
        fVar15 = fStackX_14;
      }
      uVar3 = FUN_140236674(lVar4);
      lVar7 = *(longlong *)(param_1 + 0xe0);
      if (*(int *)(lVar7 + uVar8 * 0xc) == 0) {
        uVar3 = 7;
        bVar9 = bVar10;
      }
      else {
        lVar5 = FUN_1400a6e70();
        psVar6 = (short *)FUN_140289fb4(lVar5 + 0x1b0,*(undefined4 *)(lVar7 + uVar8 * 0xc));
        if (DAT_14040b3a8 < 134.082) {
          DAT_14040b3a4 = DAT_14040b3a4 - DAT_14040b3a0;
        }
        if (psVar6 == (short *)0x0) {
          FUN_1400999a8("No tool %d in inventory",
                        *(undefined4 *)(*(longlong *)(param_1 + 0xe0) + uVar8 * 0xc));
          DAT_14040b3a8 = DAT_14040b3a8 + 2.0;
          break;
        }
        bVar10 = (*(byte *)((longlong)psVar6 + 3) & 1) != 0;
        if ((bool)bVar10) {
          uVar3 = 6;
          DAT_14040b3a4 = DAT_14040b3a4 - ((int)DAT_14040b3a0 + (int)DAT_14040b3a8);
        }
        lVar7 = FUN_1400a6e70();
        if ((int)*psVar6 == *(int *)(lVar7 + 0x100)) {
          bVar10 = bVar10 | 0x20;
          DAT_14040b3a8 = DAT_14040b3a8 + 7.0;
          uVar3 = 9;
        }
        lVar7 = *(longlong *)(param_1 + 0xe0);
        bVar9 = *(byte *)(psVar6 + 1);
        fVar12 = DAT_14040b504 * 0.5;
        *(float *)(lVar7 + 8 + uVar8 * 0xc) = fVar11 + 0.0;
        *(float *)(lVar7 + 4 + uVar8 * 0xc) = fVar12 + local_res10;
      }
      if (0.0 < DAT_14040b504 + fVar11) {
        local_c8 = local_res10;
        local_c4 = fVar11;
        FUN_140234710(lVar4,&local_c8,DAT_14040b4f4,0xffffffff,uVar3,bVar9,bVar10,0);
      }
      uVar8 = (ulonglong)((int)uVar8 + 1);
      local_res10 = local_res10 + DAT_14040b504 + DAT_14040b500;
    } while (uVar8 < (ulonglong)
                     ((*(longlong *)(param_1 + 0xe8) - *(longlong *)(param_1 + 0xe0)) / 0xc));
    if (bVar2) {
      lVar4 = FUN_1400a6e18();
      fVar11 = *(float *)(lVar4 + 0x1268);
      DAT_14040b3a4 = DAT_14040b3a4 + 0x61;
      lVar4 = FUN_1400a6e18();
      local_c8 = 0.0;
      fVar13 = *(float *)(lVar4 + 0x126c);
      local_c4 = 0.0;
      local_b8 = DAT_14040b4f4;
      local_b4 = DAT_14040b4f4;
      lVar4 = FUN_1400a6e18();
      FUN_1400826b4(lVar4 + 0x11e0,fVar14 - DAT_14040b4f4 * (fVar11 - 32.0) * 0.5,
                    fVar15 - DAT_14040b4f4 * (fVar13 - 32.0) * 0.5,0,0,&local_b8,0,0xffffffff,0,
                    &local_c8,0,0,0,0);
    }
  }
  return;
}
