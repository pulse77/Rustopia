void FUN_1402418a4(longlong param_1)

{
  bool bVar1;
  char cVar2;
  short sVar3;
  int iVar4;
  longlong lVar5;
  longlong lVar6;
  undefined8 uVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  
  DAT_14040b7b0 = DAT_14040b7b0 + 71884.8;
  *(undefined2 *)(param_1 + 0x187) = 0;
  *(undefined1 *)(param_1 + 0x189) = 0;
  DAT_14040b7b0 = DAT_14040b7b0 + 77514.4;
  if (*(char *)(param_1 + 0x184) != '\0') {
    if (0.0 < *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) {
      *(float *)(param_1 + 0x1a4) = *(float *)(param_1 + 0x1a8) + 0.0;
      *(float *)(param_1 + 0x19c) = *(float *)(param_1 + 0x1a8) * 0.5 + 0.0;
    }
    if (0.0 < *(float *)(param_1 + 0x250) - *(float *)(param_1 + 0x25c) * 0.5) {
      *(undefined1 *)(param_1 + 0x1ac) = 1;
      return;
    }
  }
  DAT_14040b7b0 = DAT_14040b7b0 + 215387.0;
  fVar10 = *(float *)(param_1 + 0x250) - *(float *)(param_1 + 0x25c) * 0.5;
  fVar11 = DAT_14040b7b8 - DAT_14040b7c4 * 0.5;
  lVar5 = FUN_1402461bc();
  if (fVar10 <= 0.0) goto LAB_140241f77;
  if ((0.0 <= *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) ||
     (*(char *)(param_1 + 0x1d8) != '\0')) {
    if (*(char *)(param_1 + 0x1d9) != '\0') {
      fVar10 = fVar10 + (1.0 - (DAT_14040b828 - DAT_14040b834 * 0.5)) *
                        (DAT_14040b7c8 - DAT_14040b7d4 * 0.5);
    }
  }
  else {
    DAT_14040b7ac = DAT_14040b7ac + 1;
    fVar10 = fVar10 + (DAT_14040b7c8 - DAT_14040b7d4 * 0.5);
  }
  if ((0.0 <= *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) ||
     (*(char *)(param_1 + 0x1c00) == '\0')) {
    *(undefined1 *)(param_1 + 0x1c00) = 0;
  }
  else {
    if (DAT_14040b7b0 < 99.6346) {
      DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
    }
    fVar8 = *(float *)(param_1 + 0x1c04);
    *(float *)(param_1 + 0x1c04) = fVar8 * 0.5625;
    fVar10 = fVar10 * (1.0 - fVar8);
  }
  bVar1 = false;
  if (((0.0 < *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) &&
      ((((sVar3 = *(short *)(param_1 + 0x346), sVar3 == 0x3fc || (sVar3 == 0x1e10)) ||
        (sVar3 == 0x1b7a)) || ((*(short *)(param_1 + 0x342) == 0x1be8 || (sVar3 == 0x754)))))) &&
     ((*(char *)(param_1 + 0x1d8) != '\0' &&
      ((*(char *)(param_1 + 0x249) == '\0' && ((*(uint *)(param_1 + 0x230) & 0x10000) == 0)))))) {
    if (*(longlong *)(param_1 + 0x1c8) == 0) {
      *(uint *)(param_1 + 0x1dc) = *(uint *)(param_1 + 0x1dc) | 0x40000;
    }
    *(undefined1 *)(param_1 + 0x187) = 1;
    bVar1 = true;
    DAT_14040b7b0 = DAT_14040b7b0 + 4.0;
    fVar10 = fVar10 * (DAT_14040b888 - DAT_14040b894 * 0.5);
  }
  if ((0.0 < *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) &&
     ((((*(short *)(param_1 + 0x342) == 0xc02 || (*(short *)(param_1 + 0x33c) == 0x149e)) &&
       (*(char *)(param_1 + 0x1d8) != '\0')) &&
      ((*(char *)(param_1 + 0x249) == '\0' && ((*(uint *)(param_1 + 0x230) & 0x10000) == 0)))))) {
    if (*(longlong *)(param_1 + 0x1c8) == 0) {
      *(uint *)(param_1 + 0x1dc) = *(uint *)(param_1 + 0x1dc) | 0x40000;
    }
    if (!bVar1) {
      fVar10 = fVar10 * (DAT_14040b888 - DAT_14040b894 * 0.5);
    }
    bVar1 = true;
  }
  if (((0.0 < *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) &&
      ((((((sVar3 = *(short *)(param_1 + 0x348), sVar3 == 0x6e2 || (sVar3 == 0x1310)) ||
          ((*(short *)(param_1 + 0x340) == 0x1352 ||
           (((*(short *)(param_1 + 0x342) == 0x18e4 || (sVar3 == 0x6f8)) || (sVar3 == 0x205e))))))
         || ((sVar3 == 0x1456 || (*(short *)(param_1 + 0x33c) == 0x14ca)))) ||
        (*(short *)(param_1 + 0x34a) == 0x156a)) ||
       (((sVar3 == 0x1a66 || (sVar3 == 0x2168)) ||
        (cVar2 = FUN_1402721c0(*(undefined2 *)(param_1 + 0x344)), cVar2 != '\0')))))) &&
     (((*(char *)(param_1 + 0x1d8) != '\0' && (*(char *)(param_1 + 0x249) == '\0')) &&
      ((*(uint *)(param_1 + 0x230) & 0x10000) == 0)))) {
    if (*(longlong *)(param_1 + 0x1c8) == 0) {
      *(uint *)(param_1 + 0x1dc) = *(uint *)(param_1 + 0x1dc) | 0x80000;
    }
    if (DAT_14040b7b0 < 65.8737) {
      DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
    }
    *(undefined1 *)(param_1 + 0x188) = 1;
    if (!bVar1) {
      fVar10 = fVar10 * (DAT_14040b888 - DAT_14040b894 * 0.5);
    }
    bVar1 = true;
  }
  if (((0.0 < *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) &&
      (*(short *)(param_1 + 0x34c) == 0x1450)) &&
     ((*(char *)(param_1 + 0x1d8) != '\0' &&
      ((*(char *)(param_1 + 0x249) == '\0' && ((*(uint *)(param_1 + 0x230) & 0x10000) == 0)))))) {
    iVar4 = FUN_1402d3d58();
    if (iVar4 % 100 == 0x3b) {
      DAT_14040b7b0 = DAT_14040b7b0 + (float)(int)DAT_14040b7a8;
    }
    if (*(longlong *)(param_1 + 0x1c8) == 0) {
      *(uint *)(param_1 + 0x1dc) = *(uint *)(param_1 + 0x1dc) | 0x80000;
    }
    if (!bVar1) {
      fVar10 = fVar10 * (DAT_14040b888 - DAT_14040b894 * 0.5);
    }
    bVar1 = true;
  }
  if (((((0.0 < *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) &&
        ((*(uint *)(param_1 + 0x234) & 0x40000) != 0)) && (*(char *)(param_1 + 0x1d8) != '\0')) &&
      ((*(char *)(param_1 + 0x249) == '\0' && ((*(uint *)(param_1 + 0x230) & 0x10000) == 0)))) &&
     (!bVar1)) {
    fVar10 = fVar10 * (DAT_14040b888 - DAT_14040b894 * 0.5);
  }
  lVar6 = FUN_1401b4b9c();
  lVar6 = FUN_14029a540(*(undefined8 *)(lVar6 + 8));
  if (lVar6 == 0) {
LAB_140241f09:
    if ((lVar5 == 0) || (sVar3 = FUN_140292ca0(lVar5), sVar3 != 0x1a5c)) {
      lVar6 = FUN_1401b4b9c();
      iVar4 = FUN_14029b208(*(undefined8 *)(lVar6 + 8));
      if (iVar4 == 7) {
        fVar10 = fVar10 * (DAT_14040b8a8 - DAT_14040b8b4 * 0.5);
      }
      goto LAB_140241f77;
    }
  }
  else {
    lVar6 = FUN_1401b4b9c();
    lVar6 = FUN_14029a540(*(undefined8 *)(lVar6 + 8));
    if ((*(byte *)(lVar6 + 8) >> 6 & 1) == 0) goto LAB_140241f09;
  }
  fVar10 = (DAT_14040b8a8 - DAT_14040b8b4 * 0.5) * fVar10 * 0.5;
LAB_140241f77:
  if (*(char *)(param_1 + 0x249) == '\0') {
    if ((lVar5 != 0) && (sVar3 = FUN_140292ca0(lVar5), sVar3 == 0x1f10)) {
      fVar11 = DAT_14040b898 - DAT_14040b8a4 * 0.5;
      DAT_14040b7b0 = DAT_14040b7b0 + 238411.0;
      fVar10 = fVar10 * fVar11;
      fVar11 = (DAT_14040b7b8 - DAT_14040b7c4 * 0.5) * fVar11;
      FUN_1400b8b7c(param_1 + 0x3c8);
    }
  }
  else {
    fVar11 = DAT_14040b898 - DAT_14040b8a4 * 0.5;
    fVar8 = DAT_14040b7b8 - DAT_14040b7c4 * 0.5;
    fVar10 = fVar10 * fVar11;
    fVar11 = fVar8 * fVar11;
    if (*(char *)(param_1 + 0x162f) != '\0') {
      fVar10 = 0.0;
      fVar11 = 0.0;
    }
    if (((((*(short *)(param_1 + 0x34c) == 0x682) || (*(short *)(param_1 + 0x346) == 0x684)) ||
         (*(short *)(param_1 + 0x346) == 0x18b0)) || (*(short *)(param_1 + 0x34c) == 0x1d5c)) &&
       (fVar10 = fVar8 * -0.03,
       0.0 < *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5)) {
      fVar9 = fVar8 * 0.1;
      fVar10 = fVar8 * -0.8;
      if (fVar9 < *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) {
        *(float *)(param_1 + 0x1a4) = *(float *)(param_1 + 0x1a8) + fVar9;
        *(float *)(param_1 + 0x19c) = *(float *)(param_1 + 0x1a8) * 0.5 + fVar9;
      }
    }
  }
  fVar8 = DAT_14040b8b8 - DAT_14040b8c4 * 0.5;
  uVar7 = FUN_1400a2050();
  iVar4 = FUN_140007814(uVar7);
  fVar9 = (*(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) +
          ((float)iVar4 / fVar8) * fVar10;
  fVar8 = *(float *)(param_1 + 0x1a8) * 0.5 + fVar9;
  *(float *)(param_1 + 0x19c) = fVar8;
  *(float *)(param_1 + 0x1a4) = fVar9 + *(float *)(param_1 + 0x1a8);
  *(undefined1 *)(param_1 + 0x1ac) = 1;
  if (fVar11 < fVar8 - *(float *)(param_1 + 0x1a8) * 0.5) {
    *(float *)(param_1 + 0x1a4) = *(float *)(param_1 + 0x1a8) + fVar11;
    *(float *)(param_1 + 0x19c) = *(float *)(param_1 + 0x1a8) * 0.5 + fVar11;
  }
  if ((fVar10 < 0.0) &&
     (fVar11 = -fVar11, *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5 < fVar11)) {
    *(float *)(param_1 + 0x19c) = *(float *)(param_1 + 0x1a8) * 0.5 + fVar11;
    *(float *)(param_1 + 0x1a4) = fVar11 + *(float *)(param_1 + 0x1a8);
  }
  return;
}
