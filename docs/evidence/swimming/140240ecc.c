/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140240ecc(longlong param_1,float param_2)

{
  char cVar1;
  undefined2 uVar2;
  int iVar3;
  undefined8 uVar4;
  longlong lVar5;
  bool bVar6;
  bool bVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  float fVar14;
  float local_res10 [2];
  float local_a8;
  undefined4 local_a4;
  float local_98;
  undefined4 local_94;
  
  if ((*(char *)(param_1 + 0x185) != '\0') &&
     (*(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5 <= 0.0)) {
    param_2 = param_2 * (DAT_14040b828 - DAT_14040b834 * 0.5);
  }
  if (*(char *)(param_1 + 0x1d9) != '\0') {
    param_2 = param_2 * (DAT_14040b828 - DAT_14040b834 * 0.5);
  }
  fVar12 = DAT_14040b8b8 - DAT_14040b8c4 * 0.5;
  uVar4 = FUN_1400a2050();
  iVar3 = FUN_140007814(uVar4);
  fVar12 = (float)iVar3 / fVar12;
  fVar8 = (float)FUN_14008c478(0x40400000,0x46e59000);
  fVar14 = fVar8 * 0.5;
  fVar10 = *(float *)(param_1 + 0x270) - *(float *)(param_1 + 0x27c) * 0.5;
  fVar13 = fVar8 + fVar10;
  fVar10 = fVar10 + fVar14;
  if ((*(char *)(param_1 + 0x249) != '\0') && ((*(byte *)(param_1 + 0x230) & 1) == 0)) {
    fVar13 = fVar8 + *(float *)(param_1 + 0x280);
    fVar10 = *(float *)(param_1 + 0x280) + fVar14;
  }
  if (*(char *)(param_1 + 0x186) == '\0') {
LAB_140241061:
    if ((*(byte *)(param_1 + 0x230) & 1) != 0) goto LAB_14024106a;
    lVar5 = FUN_1402461bc(param_1);
    if (((lVar5 != 0) && (lVar5 = FUN_1402461bc(param_1), (*(ushort *)(lVar5 + 8) >> 0xb & 1) != 0))
       && (lVar5 = FUN_1402461bc(param_1), *(short *)(lVar5 + 6) == 0)) {
      fVar10 = (fVar10 - fVar14) * 0.5;
      goto LAB_1402410d5;
    }
  }
  else {
    if ((*(byte *)(param_1 + 0x230) & 1) == 0) {
      fVar10 = (fVar10 - fVar14) * 0.6;
      fVar13 = fVar8 + fVar10;
      fVar10 = fVar10 + fVar14;
      goto LAB_140241061;
    }
LAB_14024106a:
    fVar10 = DAT_14040b8c8 - DAT_14040b8d4 * 0.5;
LAB_1402410d5:
    fVar13 = fVar8 + fVar10;
    fVar10 = fVar10 + fVar14;
  }
  fVar10 = fVar10 - fVar14;
  *(float *)(param_1 + 0x1724) = fVar10;
  if (param_2 != 0.0) {
    DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
    fVar14 = *(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5;
    if (param_2 <= 0.0) {
      fVar9 = -fVar10;
      if (fVar9 < fVar14) {
        fVar11 = (*(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5) +
                 fVar12 * param_2;
        fVar14 = *(float *)(param_1 + 0x198) * 0.5 + fVar11;
        *(float *)(param_1 + 0x194) = *(float *)(param_1 + 0x198) + fVar11;
        *(float *)(param_1 + 0x18c) = fVar14;
        if (fVar14 - *(float *)(param_1 + 0x198) * 0.5 < fVar9) {
          *(float *)(param_1 + 0x194) = *(float *)(param_1 + 0x198) + fVar9;
          *(float *)(param_1 + 0x18c) = *(float *)(param_1 + 0x198) * 0.5 + fVar9;
        }
        goto LAB_140241262;
      }
    }
    else if (fVar14 < fVar10) {
      fVar11 = (*(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5) + fVar12 * param_2;
      fVar14 = *(float *)(param_1 + 0x198);
      fVar9 = fVar14 * 0.5 + fVar11;
      *(float *)(param_1 + 0x18c) = fVar9;
      *(float *)(param_1 + 0x194) = fVar11 + fVar14;
      if (fVar10 < fVar9 - fVar14 * 0.5) {
        *(float *)(param_1 + 0x18c) = *(float *)(param_1 + 0x198) * 0.5 + fVar10;
        *(float *)(param_1 + 0x194) = fVar10 + *(float *)(param_1 + 0x198);
      }
      goto LAB_140241262;
    }
    param_2 = 0.0;
  }
LAB_140241262:
  uVar4 = FUN_1400a2050();
  iVar3 = FUN_140007814(uVar4);
  if ((*(int *)(*(longlong *)((longlong)ThreadLocalStoragePointer + (ulonglong)_tls_index * 8) + 4)
       < DAT_14040b90c) && (_Init_thread_header(&DAT_14040b90c), DAT_14040b90c == -1)) {
    _DAT_14040b908 = (float)iVar3 / 500.0;
    _Init_thread_footer(&DAT_14040b90c);
  }
  fVar14 = ABS(fVar12 - ((float)iVar3 / 500.0) * 0.5);
  if (0.3 < fVar14) {
    *(undefined4 *)(param_1 + 0x308) = 0x17;
    DAT_14040b7b0 = DAT_14040b7b0 + 154745.0;
    DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
    cVar1 = FUN_1402470e0(param_1);
    if (cVar1 != '\0') {
      local_98 = *(float *)(param_1 + 8);
      local_94 = *(undefined4 *)(param_1 + 0xc);
      local_a4 = 0;
      local_a8 = fVar14;
      uVar4 = FUN_1400a6e70();
      FUN_1401aa9f8(uVar4,&local_98,&local_a8,0x17,0);
    }
  }
  if (0.2 < ABS(*(float *)(param_1 + 0x278) -
                ((*(float *)(param_1 + 0x270) - *(float *)(param_1 + 0x27c) * 0.5) +
                *(float *)(param_1 + 0x27c)))) {
    *(undefined4 *)(param_1 + 0x308) = 0x14;
    fVar14 = *(float *)(param_1 + 0x27c);
    fVar9 = *(float *)(param_1 + 0x270);
    DAT_14040b7ac = DAT_14040b7ac + 0x58;
    cVar1 = FUN_1402470e0(param_1);
    if (cVar1 != '\0') {
      local_a8 = *(float *)(param_1 + 8);
      local_a4 = *(undefined4 *)(param_1 + 0xc);
      local_94 = 0;
      local_98 = fVar9 - fVar14 * 0.5;
      uVar4 = FUN_1400a6e70();
      FUN_1401aa9f8(uVar4,&local_a8,&local_98,0x14,0);
    }
  }
  if (0.2 < ABS(*(float *)(param_1 + 0x268) -
                ((*(float *)(param_1 + 0x260) - *(float *)(param_1 + 0x26c) * 0.5) +
                *(float *)(param_1 + 0x26c)))) {
    DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
    *(undefined4 *)(param_1 + 0x308) = 0x15;
    DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
    fVar14 = *(float *)(param_1 + 0x26c);
    fVar9 = *(float *)(param_1 + 0x260);
    cVar1 = FUN_1402470e0(param_1);
    if (cVar1 != '\0') {
      local_a8 = *(float *)(param_1 + 8);
      local_a4 = *(undefined4 *)(param_1 + 0xc);
      local_94 = 0;
      local_98 = fVar9 - fVar14 * 0.5;
      uVar4 = FUN_1400a6e70();
      FUN_1401aa9f8(uVar4,&local_a8,&local_98,0x15,0);
    }
  }
  if (0.2 < ABS(fVar13 - (fVar8 + fVar10))) {
    DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
    *(undefined4 *)(param_1 + 0x308) = 0x16;
    iVar3 = (int)DAT_14040b7b0;
    DAT_14040b7b0 = DAT_14040b7b0 + 37180.2;
    DAT_14040b7ac = DAT_14040b7ac - (DAT_14040b7a8 + iVar3);
    cVar1 = FUN_1402470e0(param_1);
    if (cVar1 != '\0') {
      local_a8 = *(float *)(param_1 + 8);
      local_a4 = *(undefined4 *)(param_1 + 0xc);
      local_94 = 0;
      local_98 = fVar10;
      uVar4 = FUN_1400a6e70();
      FUN_1401aa9f8(uVar4,&local_a8,&local_98,0x16,0);
    }
  }
  if (((param_2 == 0.0) && (*(char *)(param_1 + 0x1d9) == '\0')) &&
     (*(char *)(param_1 + 0x185) == '\0')) {
    local_res10[0] = *(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5;
    FUN_14008e514(local_res10,0,(DAT_14040b808 - DAT_14040b814 * 0.5) * fVar12);
    *(float *)(param_1 + 0x194) = *(float *)(param_1 + 0x198) + local_res10[0];
    *(float *)(param_1 + 0x18c) = *(float *)(param_1 + 0x198) * 0.5 + local_res10[0];
  }
  lVar5 = FUN_1402461bc(param_1);
  if (lVar5 != 0) {
    uVar4 = FUN_1402461bc(param_1);
    uVar2 = FUN_140292ca0(uVar4);
    uVar4 = FUN_1400a20d8();
    lVar5 = FUN_140278860(uVar4,uVar2);
    if (*(int *)(lVar5 + 4) == 0x3c) {
      DAT_14040b7ac = DAT_14040b7ac + 1;
      lVar5 = FUN_1402461bc(param_1);
      fVar12 = DAT_14040b7e8 - DAT_14040b7f4 * 0.5;
      fVar8 = *(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5;
      if ((*(byte *)(lVar5 + 8) >> 5 & 1) == 0) {
        fVar12 = -fVar12;
        if ((fVar8 < fVar12) ||
           ((0.0 <= *(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5 &&
            (fVar12 = DAT_14040b7d8 - DAT_14040b7e4 * 0.5,
            *(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5 < fVar12)))) {
          *(float *)(param_1 + 0x194) = *(float *)(param_1 + 0x198) + fVar12;
          *(float *)(param_1 + 0x18c) = *(float *)(param_1 + 0x198) * 0.5 + fVar12;
        }
        fVar8 = *(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5;
        bVar7 = fVar8 == fVar10;
        bVar6 = fVar8 < fVar10;
      }
      else {
        if ((fVar12 < fVar8) ||
           ((*(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5 <= 0.0 &&
            (fVar12 = -(DAT_14040b7d8 - DAT_14040b7e4 * 0.5),
            fVar12 < *(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5)))) {
          *(float *)(param_1 + 0x194) = *(float *)(param_1 + 0x198) + fVar12;
          *(float *)(param_1 + 0x18c) = *(float *)(param_1 + 0x198) * 0.5 + fVar12;
        }
        fVar10 = -fVar10;
        fVar8 = *(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5;
        bVar7 = fVar10 == fVar8;
        bVar6 = fVar10 < fVar8;
      }
      if (!bVar6 && !bVar7) {
        *(float *)(param_1 + 0x194) = *(float *)(param_1 + 0x198) + fVar10;
        *(float *)(param_1 + 0x18c) = *(float *)(param_1 + 0x198) * 0.5 + fVar10;
      }
    }
  }
  return;
}
