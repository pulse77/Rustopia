
void FUN_1400bfff0(longlong param_1)

{
  float *pfVar1;
  float *pfVar2;
  uint uVar3;
  char cVar4;
  ushort uVar5;
  ulonglong uVar6;
  undefined8 uVar7;
  float fVar8;
  float fVar9;
  
  if (DAT_14040a878 < 72.4024) {
    DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
  }
  if (*(char *)(param_1 + 0x125f) == '\0') {
    *(undefined1 *)(param_1 + 0x1294) = 2;
    FUN_1400bf68c(param_1);
    return;
  }
  if (*(float *)(param_1 + 0x1238) == 0.0) {
    *(undefined1 *)(param_1 + 0x1294) = 0;
    FUN_1400bf0d4();
    return;
  }
  if (*(char *)(param_1 + 0x1260) != '\0') {
    DAT_14040a878 = DAT_14040a878 + 1.0;
    FUN_1400c0770();
    return;
  }
  fVar9 = (ABS(*(float *)(param_1 + 0x1238)) * *(float *)(param_1 + 0x1314) * 20.0) /
          *(float *)(param_1 + 0x135c);
  cVar4 = FUN_14027bdac(*(undefined2 *)(param_1 + 0x16));
  if (((cVar4 != '\0') && (*(short *)(param_1 + 0x16) != 0x3f4)) ||
     ((*(short *)(param_1 + 0x12) == 0x6f4 && ((*(byte *)(param_1 + 0x1226) & 1) == 0)))) {
    fVar9 = fVar9 * 0.5;
  }
  pfVar1 = (float *)(param_1 + 0x12b4);
  FUN_14008e514(pfVar1,*(undefined4 *)(param_1 + 0x12b8),fVar9);
  pfVar2 = (float *)(param_1 + 0x12bc);
  FUN_14008e514(pfVar2,*(undefined4 *)(param_1 + 0x12c0),fVar9);
  if (*(short *)(param_1 + 0x16) != 0x1eee) {
    *(undefined1 *)(param_1 + 0x12d0) = 0;
    if (*(char *)(param_1 + 0x12d1) == '\0') {
      if (*pfVar1 <= *(float *)(param_1 + 0x12b8)) {
        *(undefined1 *)(param_1 + 0x12d1) = 1;
        *(undefined1 *)(param_1 + 0x12a8) = 1;
        DAT_14040a874 = DAT_14040a874 + 1;
        *pfVar1 = *(float *)(param_1 + 0x12b8);
        *(undefined4 *)(param_1 + 0x12b8) = 0x3f800000;
        *(undefined4 *)(param_1 + 0x12c0) = 0xc0000000;
      }
    }
    else if (*pfVar2 <= *(float *)(param_1 + 0x12c0)) {
      DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
      *(undefined1 *)(param_1 + 0x12d1) = 0;
      DAT_14040a874 = DAT_14040a874 + 1;
      *pfVar2 = *(float *)(param_1 + 0x12c0);
      *(undefined4 *)(param_1 + 0x12c0) = 0x3f800000;
      *(undefined1 *)(param_1 + 0x12a8) = 0;
      *(undefined4 *)(param_1 + 0x12b8) = 0xc0000000;
    }
  }
  uVar3 = *(uint *)(param_1 + 0x1224);
  if (((uVar3 & 0x10000) == 0) &&
     ((*(short *)(param_1 + 0x1a) == 0x1cee ||
      ((uVar5 = *(short *)(param_1 + 0x1a) + 0xdf10, uVar5 < 7 &&
       ((0x55U >> (uVar5 & 0x1f) & 1) != 0)))))) {
    FUN_1400d1dcc(param_1);
    return;
  }
  if (*(short *)(param_1 + 0x1a) == 0xb4a) {
    FUN_14008bba4(param_1 + 0x12c4,0x43a78000,*(float *)(param_1 + 0x1314) * 600.0);
    uVar7 = 400;
  }
  else {
    if (*(short *)(param_1 + 0x1a) != 0x10b6) {
      if ((uVar3 >> 0x11 & 1) != 0) {
        fVar8 = ((ABS(*(float *)(param_1 + 0x1238)) * 800.0) / *(float *)(param_1 + 0x135c) + 400.0)
                * *(float *)(param_1 + 0x1314);
        fVar9 = 6000.0;
        if (fVar8 <= 6000.0) {
          fVar9 = fVar8;
        }
        fVar8 = -6000.0;
        if (-6000.0 <= fVar9) {
          fVar8 = fVar9;
        }
        fVar9 = *(float *)(param_1 + 0x12c8) - fVar8;
        fVar8 = fVar8 + *(float *)(param_1 + 0x12c4);
        *(float *)(param_1 + 0x12c8) = fVar9;
        *(float *)(param_1 + 0x12c4) = fVar8;
        if (360.0 <= fVar8) {
          do {
            fVar8 = fVar8 + -360.0;
          } while (360.0 <= fVar8);
          *(float *)(param_1 + 0x12c4) = fVar8;
        }
        if (0.0 <= fVar9) {
          return;
        }
        do {
          fVar9 = fVar9 + 360.0;
        } while (fVar9 < 0.0);
        *(float *)(param_1 + 0x12c8) = fVar9;
        return;
      }
      if ((uVar3 & 0x10000) != 0) {
        FUN_1400c5040(param_1);
        return;
      }
      cVar4 = FUN_14027bdac(*(undefined2 *)(param_1 + 0x16));
      if (cVar4 == '\0') {
        if (*(short *)(param_1 + 0x16) == 0x2f8) {
          FUN_14008bba4(param_1 + 0x12c4,0,*(float *)(param_1 + 0x1314) * 900.0);
          FUN_14008bba4(param_1 + 0x12c8,0,*(float *)(param_1 + 0x1314) * 900.0);
          fVar9 = 45.8687;
LAB_1400c0484:
          if (fVar9 <= DAT_14040a878) {
            return;
          }
          DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
          return;
        }
        cVar4 = FUN_14027bfd0(*(undefined2 *)(param_1 + 0x16));
        if (((cVar4 != '\0') && (*(short *)(param_1 + 0x16) != 0xc9e)) ||
           (uVar6 = FUN_1400b8f08(param_1), (uVar6 & 4) != 0)) {
          FUN_14008bba4(param_1 + 0x12c4,0x439d8000,*(float *)(param_1 + 0x1314) * 300.0);
          FUN_14008bba4(param_1 + 0x12c8,0x42340000,*(float *)(param_1 + 0x1314) * 300.0);
          DAT_14040a874 = DAT_14040a874 + 0x58;
          return;
        }
        if ((*(short *)(param_1 + 0x16) == 0x1d08) || (*(short *)(param_1 + 0x16) == 0x1ee4)) {
          FUN_14008bba4(param_1 + 0x12c4,0x43870000,*(float *)(param_1 + 0x1314) * 900.0);
          FUN_14008bba4(param_1 + 0x12c8,0x41a00000,*(float *)(param_1 + 0x1314) * 900.0);
          *pfVar2 = 0.0;
          *pfVar1 = 0.0;
          return;
        }
        cVar4 = FUN_14027bd20(*(undefined2 *)(param_1 + 0x16));
        if ((((cVar4 == '\0') &&
             (cVar4 = FUN_14027c760(*(undefined2 *)(param_1 + 0x16)), cVar4 == '\0')) &&
            ((cVar4 = FUN_14027bed4(*(undefined2 *)(param_1 + 0x16)), cVar4 == '\0' &&
             (((cVar4 = FUN_14027c788(*(undefined2 *)(param_1 + 0x16)), cVar4 == '\0' &&
               (*(short *)(param_1 + 0x16) != 0xc9e)) && (*(short *)(param_1 + 0x16) != 0x1b54))))))
           && (*(short *)(param_1 + 0x16) != 0x1de6)) {
          fVar9 = (*pfVar1 + 1.0) * 20.0;
          if (fVar9 < 0.0) {
            fVar9 = fVar9 + 360.0;
          }
          FUN_14008bba4(param_1 + 0x12c4,fVar9,*(float *)(param_1 + 0x1314) * 900.0);
          fVar9 = (*pfVar2 + 1.0) * 20.0;
          if (fVar9 < 0.0) {
            fVar9 = fVar9 + 360.0;
          }
        }
        else {
          if (*(short *)(param_1 + 0x16) != 0x1b46) {
            FUN_14008bba4(param_1 + 0x12c4,0x43a50000,*(float *)(param_1 + 0x1314) * 900.0);
            FUN_14008bba4(param_1 + 0x12c8,0x43960000,*(float *)(param_1 + 0x1314) * 900.0);
            fVar9 = 123.611;
            goto LAB_1400c0484;
          }
          fVar9 = (*pfVar2 - 1.0) * 20.0;
          if (fVar9 < 0.0) {
            fVar9 = fVar9 + 360.0;
            DAT_14040a874 = DAT_14040a874 + ((2 - DAT_14040a870) - (int)DAT_14040a878);
          }
          FUN_14008bba4(param_1 + 0x12c4,fVar9,*(float *)(param_1 + 0x1314) * 900.0);
          DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
        }
      }
      else {
        fVar9 = (*pfVar1 + 1.0) * 10.0 - 45.0;
        FUN_14008bba4(param_1 + 0x12c4,fVar9,*(float *)(param_1 + 0x1314) * 900.0);
      }
      fVar8 = *(float *)(param_1 + 0x1314);
      goto LAB_1400c06e5;
    }
    DAT_14040a878 = DAT_14040a878 + 1.0;
    FUN_14008bba4(param_1 + 0x12c4,0x43a78000,*(float *)(param_1 + 0x1314) * 600.0);
    if (DAT_14040a878 < 5.61562) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    uVar7 = 800;
  }
  fVar8 = *(float *)(param_1 + 0x1314);
  fVar9 = (float)FUN_14009045c(uVar7);
  fVar9 = fVar9 * 10.0 + 270.0;
LAB_1400c06e5:
  FUN_14008bba4(param_1 + 0x12c8,fVar9,fVar8 * 900.0);
  return;
}

