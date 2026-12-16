
void FUN_1400bec2c(longlong param_1)

{
  float *pfVar1;
  char cVar2;
  int iVar3;
  float fVar4;
  float fVar5;
  
  if (*(char *)(param_1 + 0x125f) != '\0') {
    *(undefined1 *)(param_1 + 0x1294) = 0;
    DAT_14040a878 = DAT_14040a878 + 2.0;
    FUN_1400bf0d4();
    return;
  }
  if (*(char *)(param_1 + 0x1261) == '\0') {
    DAT_14040a874 = DAT_14040a874 + 1;
    *(undefined1 *)(param_1 + 0x1294) = 2;
    FUN_1400bf68c();
    DAT_14040a874 = DAT_14040a874 + 0x5d;
    return;
  }
  fVar4 = (float)FUN_14000ebec(param_1 + 0x1238);
  fVar4 = (*(float *)(param_1 + 0x1314) * 20.0 * ABS(fVar4)) / *(float *)(param_1 + 0x135c);
  cVar2 = FUN_14027bdac(*(undefined2 *)(param_1 + 0x16));
  if ((cVar2 != '\0') && (*(short *)(param_1 + 0x16) != 0x3f4)) {
    fVar4 = fVar4 * 0.5;
  }
  pfVar1 = (float *)(param_1 + 0x12b4);
  if (*(char *)(param_1 + 0x1267) == '\0') {
    FUN_14008e514(pfVar1,*(undefined4 *)(param_1 + 0x12b8),fVar4);
    FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),fVar4);
    *(undefined1 *)(param_1 + 0x12d0) = 0x1c;
    DAT_14040a874 = DAT_14040a874 + 0x55;
  }
  else {
    FUN_14008e514(pfVar1,*(undefined4 *)(param_1 + 0x12b8),0);
    FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),0);
    *(byte *)(param_1 + 0x12d0) = -(*(short *)(param_1 + 0x16) != 0x1b54) & 8;
  }
  if (*(char *)(param_1 + 0x12d1) == '\0') {
    DAT_14040a874 = DAT_14040a874 + 1;
    if (*pfVar1 <= *(float *)(param_1 + 0x12b8)) {
      DAT_14040a878 = DAT_14040a878 + 58555.6;
      *pfVar1 = *(float *)(param_1 + 0x12b8);
      *(undefined4 *)(param_1 + 0x12b8) = 0x3f800000;
      *(undefined1 *)(param_1 + 0x12d1) = 1;
      *(undefined1 *)(param_1 + 0x12a8) = 1;
      DAT_14040a874 = DAT_14040a874 + 0x1d;
      *(undefined4 *)(param_1 + 0x12c0) = 0xc0000000;
    }
  }
  else if (*(float *)(param_1 + 0x12bc) <= *(float *)(param_1 + 0x12c0)) {
    *(undefined1 *)(param_1 + 0x12d1) = 0;
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    *(undefined1 *)(param_1 + 0x12a8) = 0;
    DAT_14040a878 = DAT_14040a878 + 272638.0;
    *(float *)(param_1 + 0x12bc) = *(float *)(param_1 + 0x12c0);
    *(undefined4 *)(param_1 + 0x12c0) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x12b8) = 0xc0000000;
  }
  if (*(char *)(param_1 + 0x1267) == '\0') {
    cVar2 = FUN_14027bdac(*(undefined2 *)(param_1 + 0x16));
    if (cVar2 == '\0') {
      if (*(short *)(param_1 + 0x16) == 0x2f8) {
        iVar3 = FUN_1402d3d58();
        if (iVar3 % 100 == 0x1d) {
          DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
        }
        fVar4 = *(float *)(param_1 + 0x1314);
        goto LAB_1400bee8d;
      }
      cVar2 = FUN_14027bfd0(*(undefined2 *)(param_1 + 0x16));
      if ((cVar2 != '\0') && (*(short *)(param_1 + 0x16) != 0xc9e)) {
        fVar4 = *(float *)(param_1 + 0x1314);
        goto LAB_1400bef9b;
      }
      cVar2 = FUN_14027bd20(*(undefined2 *)(param_1 + 0x16));
      if ((((cVar2 == '\0') &&
           (cVar2 = FUN_14027c760(*(undefined2 *)(param_1 + 0x16)), cVar2 == '\0')) &&
          (cVar2 = FUN_14027bed4(*(undefined2 *)(param_1 + 0x16)), cVar2 == '\0')) &&
         ((*(short *)(param_1 + 0x16) != 0xc9e && (*(short *)(param_1 + 0x16) != 0x1de6)))) {
        fVar4 = fVar4 * 30.0 + *(float *)(param_1 + 0x12c4);
        *(float *)(param_1 + 0x12c4) = fVar4;
        if (360.0 <= fVar4) {
          *(float *)(param_1 + 0x12c4) = fVar4 - 360.0;
        }
        fVar4 = *(float *)(param_1 + 0x12c4) + 180.0;
        *(float *)(param_1 + 0x12c8) = fVar4;
        if (fVar4 < 360.0) {
          return;
        }
        *(float *)(param_1 + 0x12c8) = fVar4 - 360.0;
        return;
      }
      FUN_14008bba4(param_1 + 0x12c4,0x43a50000,*(float *)(param_1 + 0x1314) * 900.0);
      fVar4 = 300.0;
    }
    else {
      fVar4 = (*pfVar1 + 1.0) * 10.0 - 45.0;
      FUN_14008bba4(param_1 + 0x12c4,fVar4,*(float *)(param_1 + 0x1314) * 900.0);
      DAT_14040a878 = DAT_14040a878 + 111001.0;
    }
  }
  else {
    fVar4 = *(float *)(param_1 + 0x1314);
    if (*(short *)(param_1 + 0x16) != 0x1b54) {
LAB_1400bef9b:
      FUN_14008bba4(param_1 + 0x12c4,0x439d8000,fVar4 * 300.0);
      fVar5 = *(float *)(param_1 + 0x1314) * 300.0;
      fVar4 = 45.0;
      goto LAB_1400bf0a1;
    }
LAB_1400bee8d:
    FUN_14008bba4(param_1 + 0x12c4,0,fVar4 * 900.0);
    fVar4 = 0.0;
  }
  fVar5 = *(float *)(param_1 + 0x1314) * 900.0;
LAB_1400bf0a1:
  FUN_14008bba4(param_1 + 0x12c8,fVar4,fVar5);
  return;
}

