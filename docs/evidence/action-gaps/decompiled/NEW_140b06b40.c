
void FUN_140b06b40(longlong param_1)

{
  uint uVar1;
  double dVar2;
  char cVar3;
  undefined1 uVar4;
  longlong lVar5;
  undefined8 uVar6;
  int *piVar7;
  longlong lVar8;
  longlong lVar9;
  int iVar10;
  int iVar11;
  int iVar12;
  undefined4 uVar13;
  float fVar14;
  float fStackX_8;
  float fStackX_c;
  float fStackX_10;
  float fStackX_14;
  undefined4 uVar15;
  undefined1 auStack_a8 [32];
  longlong alStack_88 [2];
  undefined1 uStack_78;
  
  lVar9 = 0;
  iVar12 = 0;
  if (*(longlong *)(param_1 + 0x128) == 0) {
    iVar11 = *(int *)(param_1 + 0x2ac) + -1;
    iVar10 = iVar12;
    if (-1 < iVar11) {
      iVar10 = iVar11;
    }
    *(int *)(param_1 + 0x2ac) = iVar10;
    if ((*(byte *)(param_1 + 400) & 1) != 0) {
      lVar5 = FUN_140c9a690();
      iVar10 = *(int *)(lVar5 + 0xc);
      lVar5 = FUN_140b20110(param_1,auStack_a8);
      if ((float)iVar10 * 32.0 - (*(float *)(lVar5 + 0xc) - *(float *)(lVar5 + 4)) <
          *(float *)(param_1 + 0xc)) {
        lVar5 = FUN_140c9a690();
        iVar10 = *(int *)(lVar5 + 0xc);
        lVar5 = FUN_140b20110(param_1,auStack_a8);
        *(float *)(param_1 + 0xc) =
             (float)iVar10 * 32.0 - (*(float *)(lVar5 + 0xc) - *(float *)(lVar5 + 4));
      }
      if (*(char *)(param_1 + 0x1a8) != '\0') {
        return;
      }
    }
  }
  if (*(float *)(param_1 + 0xfc) - *(float *)(param_1 + 0x108) * 0.5 < 0.0) {
LAB_140b072e2:
    *(undefined1 *)(param_1 + 0xe0) = 0;
    return;
  }
  fVar14 = 1.0;
  uStack_78 = 0;
  alStack_88[0] = 0;
  alStack_88[1] = 0;
  uVar6 = FUN_14062cbe0(auStack_a8,&DAT_14228dfb8);
  uVar15 = (undefined4)((ulonglong)alStack_88 >> 0x20);
  cVar3 = FUN_140b20450(param_1,uVar6);
  lVar5 = alStack_88[0];
  if (cVar3 == '\0') {
    if (*(char *)(param_1 + 0xe0) != '\0') {
      *(undefined1 *)(param_1 + 0x148) = 1;
      *(undefined1 *)(param_1 + 0xe0) = 0;
      return;
    }
    iVar10 = *(int *)(param_1 + 0x2b0) + -1;
    *(undefined1 *)(param_1 + 0xe0) = 0;
    if (-1 < iVar10) {
      iVar12 = iVar10;
    }
    *(int *)(param_1 + 0x2b0) = iVar12;
    return;
  }
  if (alStack_88[0] == 0) {
    return;
  }
  if (*(int *)(alStack_88[0] + 0x60) == 2) {
    if ((float)((int)*(float *)(param_1 + 0x14) + (int)*(float *)(param_1 + 0xc)) !=
        *(float *)(alStack_88[0] + 0x68)) goto LAB_140b072e2;
    if ((*(byte *)(param_1 + 400) & 1) == 0) {
      uVar13 = FUN_1417c8d40();
      *(undefined4 *)(param_1 + 0xc) = uVar13;
    }
  }
  if (*(int *)(lVar5 + 0x60) == 7) goto LAB_140b072e2;
  lVar5 = FUN_140c6c5d0(lVar5);
  if (*(int *)(lVar5 + 4) == 6) {
    if (*(longlong *)(param_1 + 0x128) == 0) {
      uVar1 = *(uint *)(param_1 + 400);
      if (((((uVar1 & 1) == 0) && ((uVar1 >> 0xb & 1) == 0)) && ((uVar1 >> 10 & 1) == 0)) &&
         (*(int *)(param_1 + 0x140) == 0)) {
        if (((ABS(*(float *)(param_1 + 0xec) - *(float *)(param_1 + 0xf8) * 0.5) < 140.0) &&
            (ABS(*(float *)(param_1 + 0xfc) - *(float *)(param_1 + 0x108) * 0.5) < 200.0)) &&
           ((*(int *)(param_1 + 0x2ac) = *(int *)(param_1 + 0x2ac) + 2,
            0x14 < *(int *)(param_1 + 0x2ac) && (cVar3 = FUN_140af3b10(param_1), cVar3 != '\0')))) {
          uVar6 = FUN_140b3c030();
          fStackX_8 = *(float *)(param_1 + 0xec) - *(float *)(param_1 + 0xf8) * 0.5;
          fStackX_c = *(float *)(param_1 + 0xfc) - *(float *)(param_1 + 0x108) * 0.5;
          fStackX_14 = *(float *)(param_1 + 0xc);
          fStackX_8 = fStackX_8 + fStackX_8;
          fStackX_c = fStackX_c + fStackX_c;
          fStackX_10 = *(float *)(param_1 + 8);
          FUN_140b40be0(uVar6,&fStackX_10,&fStackX_8,3,
                        CONCAT44(uVar15,*(undefined4 *)(param_1 + 0x2ac)));
        }
      }
      else {
        *(undefined8 *)(param_1 + 0x2ac) = 0;
      }
    }
  }
  else {
    lVar5 = FUN_140c6c5d0(alStack_88[0]);
    if ((((*(int *)(lVar5 + 4) == 0x10) ||
         (lVar5 = FUN_140c6c5d0(alStack_88[0]), *(int *)(lVar5 + 4) == 0x19)) ||
        (lVar5 = FUN_140c6c5d0(alStack_88[0]), *(int *)(lVar5 + 4) == 0x88)) ||
       ((*(ushort *)(alStack_88[0] + 0x52) & 0x1000) != 0)) {
      uVar1 = *(uint *)(param_1 + 400);
      if (((((uVar1 & 1) == 0) && ((uVar1 >> 0xb & 1) == 0)) &&
          (((uVar1 >> 9 & 1) == 0 &&
           ((*(int *)(param_1 + 0x140) == 0 &&
            (ABS(*(float *)(param_1 + 0xec) - *(float *)(param_1 + 0xf8) * 0.5) < 140.0)))))) &&
         ((ABS(*(float *)(param_1 + 0xfc) - *(float *)(param_1 + 0x108) * 0.5) < 200.0 &&
          ((*(int *)(param_1 + 0x2b0) = *(int *)(param_1 + 0x2b0) + 2,
           0x19 < *(int *)(param_1 + 0x2b0) && (cVar3 = FUN_140af3b10(param_1), cVar3 != '\0'))))))
      {
        uVar6 = FUN_140b3c030();
        fStackX_10 = *(float *)(param_1 + 0xec) - *(float *)(param_1 + 0xf8) * 0.5;
        fStackX_14 = *(float *)(param_1 + 0xfc) - *(float *)(param_1 + 0x108) * 0.5;
        fStackX_8 = fStackX_10 + fStackX_10;
        fStackX_c = fStackX_14 + fStackX_14;
        FUN_140b40be0(uVar6,&fStackX_10,&fStackX_8,4,
                      CONCAT44(uVar15,*(undefined4 *)(param_1 + 0x2b0)));
      }
      cVar3 = FUN_140af98f0(param_1);
      if (cVar3 != '\0') {
        FUN_140b106c0(param_1);
      }
    }
    else {
      lVar5 = FUN_140c6c5d0();
      if ((*(int *)(lVar5 + 4) == 0x87) && ((*(uint *)(param_1 + 0x198) & 0x200) == 0)) {
        uVar6 = FUN_140b3c030();
        FUN_140b57120(uVar6,alStack_88[0],0xe90);
      }
      else {
        lVar5 = FUN_140c6c5d0(alStack_88[0]);
        if (*(int *)(lVar5 + 4) == 0x90) {
          if ((*(byte *)(alStack_88[0] + 0x52) & 0x20) != 0) {
            fVar14 = -1.0;
          }
          lVar5 = FUN_140639fa0();
          dVar2 = (double)FUN_1417c9610(SUB84(((double)(longlong)*(double *)(lVar5 + 0x20) /
                                              1000000000.0) * (double)(fVar14 * 100.0),0));
          *(float *)(param_1 + 8) = (float)dVar2 + *(float *)(param_1 + 8);
        }
        else {
          lVar5 = FUN_140b3c030();
          iVar10 = 1;
          if ((*(char *)(lVar5 + 0xf0) != '\0') && (1000 < *(int *)(param_1 + 0x2b0))) {
            iVar10 = 1;
            if ((uint)*(ushort *)(alStack_88[0] + 0x56) != *(uint *)(param_1 + 0x37a8)) {
              iVar10 = 100;
            }
          }
          iVar10 = *(int *)(param_1 + 0x2b0) - iVar10;
          if (-1 < iVar10) {
            iVar12 = iVar10;
          }
          *(int *)(param_1 + 0x2b0) = iVar12;
        }
      }
    }
  }
  *(uint *)(param_1 + 0x37a8) = (uint)*(ushort *)(alStack_88[0] + 0x56);
  lVar5 = FUN_140c6c5d0();
  if (((*(int *)(lVar5 + 4) == 0x1d) ||
      (piVar7 = (int *)FUN_140c6c5d0(alStack_88[0]), *piVar7 == 0x15e2)) ||
     ((((*(short *)(param_1 + 0x2d8) == 0x1cf0 && (*(short *)(param_1 + 0x2d6) == 0x1cf2)) ||
       (((*(short *)(param_1 + 0x2e6) == 0x20b6 || (*(short *)(param_1 + 0x2d8) == 0x2376)) ||
        (*(short *)(param_1 + 0x2dc) == 0x28a4)))) ||
      (lVar5 = lVar9, *(short *)(param_1 + 0x2dc) == 0x36fc)))) {
LAB_140b07262:
    if (*(short *)(param_1 + 0x2dc) != 0x152a) {
      do {
        uVar6 = FUN_140c36220();
        lVar5 = FUN_140c35cf0(uVar6,*(undefined2 *)(param_1 + 0x2d6 + lVar9 * 2));
        if ((lVar5 != 0) && (*(int *)(lVar5 + 0x7cc) == 2)) goto LAB_140b071c7;
        lVar9 = lVar9 + 1;
      } while (lVar9 < 9);
      uVar4 = 1;
      goto LAB_140b071c9;
    }
  }
  else {
    do {
      uVar6 = FUN_140c36220();
      lVar8 = FUN_140c35cf0(uVar6,*(undefined2 *)(param_1 + 0x2d6 + lVar5 * 2));
      if ((lVar8 != 0) && (*(int *)(lVar8 + 0x7cc) == 1)) goto LAB_140b07262;
      lVar5 = lVar5 + 1;
    } while (lVar5 < 9);
  }
LAB_140b071c7:
  uVar4 = 0;
LAB_140b071c9:
  *(undefined1 *)(param_1 + 0xe1) = uVar4;
  lVar9 = FUN_140c6c5d0(alStack_88[0]);
  *(bool *)(param_1 + 0xe2) = *(int *)(lVar9 + 4) == 0x80;
  if (0.0 <= *(float *)(param_1 + 0xfc) - *(float *)(param_1 + 0x108) * 0.5) {
    *(undefined1 *)(param_1 + 0xe3) = 0;
  }
  *(undefined1 *)(param_1 + 0x139) = 0;
  iVar12 = *(int *)(param_1 + 0xdc);
  if (*(int *)(param_1 + 0xdc) <= *(int *)(param_1 + 0xd0)) {
    iVar12 = *(int *)(param_1 + 0xd0);
  }
  *(undefined1 *)(param_1 + 0xe0) = 1;
  *(int *)(param_1 + 0xdc) = iVar12;
  *(undefined4 *)(param_1 + 0xd0) = 0;
  if ((*(byte *)(param_1 + 400) & 2) != 0) {
    *(undefined1 *)(param_1 + 0x208) = 1;
  }
  if (*(char *)(param_1 + 0x1b8) == '\0') {
    return;
  }
  *(undefined1 *)(param_1 + 0x1b9) = 1;
  return;
}

