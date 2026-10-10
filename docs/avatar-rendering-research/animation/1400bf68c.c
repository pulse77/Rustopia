
void FUN_1400bf68c(longlong param_1)

{
  ushort uVar1;
  undefined4 uVar2;
  undefined4 uVar3;
  float fVar4;
  
  if (*(char *)(param_1 + 0x125f) == '\0') {
    if (*(char *)(param_1 + 0x1261) == '\0') {
      FUN_14008e514(param_1 + 0x12b4,*(undefined4 *)(param_1 + 0x12b8),
                    *(float *)(param_1 + 0x1314) * 30.0);
      FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                    *(float *)(param_1 + 0x1314) * 30.0);
      if (0.0 < *(float *)(param_1 + 0x123c) || *(float *)(param_1 + 0x123c) == 0.0) {
        uVar3 = 0x43a50000;
        *(undefined1 *)(param_1 + 0x12d0) = 2;
        DAT_14040a874 = DAT_14040a874 + ((0x2e - DAT_14040a870) - (int)DAT_14040a878);
        *(undefined4 *)(param_1 + 0x12b8) = 0xc0000000;
        fVar4 = *(float *)(param_1 + 0x1314) * 200.0;
        *(undefined4 *)(param_1 + 0x12c0) = 0xc0000000;
        if ((*(char *)(param_1 + 0x1263) != '\0') &&
           (((((*(short *)(param_1 + 0x1a) == 0x3fc || (*(short *)(param_1 + 0x1a) == 0x754)) ||
              (*(short *)(param_1 + 0x1c) == 0x1310)) ||
             ((*(short *)(param_1 + 0x14) == 0x1352 || (*(short *)(param_1 + 0x16) != 0x18e4)))) ||
            ((*(short *)(param_1 + 0x20) == 0x17b0 || (*(short *)(param_1 + 0x1a) == 0x1b7a)))))) {
          uVar3 = 0x43480000;
        }
        uVar2 = uVar3;
        if (*(short *)(param_1 + 0x1a) == 0x1cb6) {
          fVar4 = *(float *)(param_1 + 0x1314) * 500.0;
          if (*(float *)(param_1 + 0x12c4) < 270.0) {
            uVar2 = 0x43870000;
          }
          if (270.0 < *(float *)(param_1 + 0x12c4)) {
            uVar2 = 0x43340000;
          }
          if (*(float *)(param_1 + 0x12c8) < 90.0) {
            uVar3 = 0x43070000;
          }
          if (90.0 < *(float *)(param_1 + 0x12c8)) {
            uVar3 = 0x42340000;
          }
        }
        if (*(char *)(param_1 + 0x16bc) != '\0') {
          uVar2 = 0x42e60000;
          uVar3 = 0x43750000;
          *(undefined1 *)(param_1 + 0x12d0) = 3;
          DAT_14040a874 = DAT_14040a874 + 1;
        }
      }
      else {
        uVar2 = 0x43480000;
        fVar4 = *(float *)(param_1 + 0x1314) * 900.0;
        uVar3 = 0x43480000;
        *(undefined4 *)(param_1 + 0x12b8) = 0x3f800000;
        *(undefined4 *)(param_1 + 0x12c0) = 0x3f800000;
        *(undefined1 *)(param_1 + 0x12d0) = 1;
        DAT_14040a874 = DAT_14040a874 + 0x22;
        if (*(short *)(param_1 + 0x1a) == 0x1cb6) {
          fVar4 = *(float *)(param_1 + 0x1314) * 500.0;
          if (*(float *)(param_1 + 0x12c4) < 270.0) {
            uVar2 = 0x43870000;
          }
          if (270.0 < *(float *)(param_1 + 0x12c4)) {
            uVar2 = 0x43340000;
          }
          if (*(float *)(param_1 + 0x12c8) < 90.0) {
            uVar3 = 0x43070000;
          }
          if (90.0 < *(float *)(param_1 + 0x12c8)) {
            uVar3 = 0x42340000;
          }
        }
      }
      if ((*(byte *)(param_1 + 0x1226) & 1) == 0) {
        if ((*(short *)(param_1 + 0x1a) == 0x1cee) ||
           ((uVar1 = *(short *)(param_1 + 0x1a) + 0xdf10, uVar1 < 7 &&
            ((0x55U >> (uVar1 & 0x1f) & 1) != 0)))) {
          DAT_14040a878 = DAT_14040a878 + 0.0;
          FUN_1400d1dcc(param_1,uVar2);
        }
        else {
          FUN_14008bba4(param_1 + 0x12c4,uVar2,fVar4);
          FUN_14008bba4(param_1 + 0x12c8,uVar3,fVar4);
        }
      }
      else {
        DAT_14040a874 = DAT_14040a874 + 1;
        FUN_1400c5040(param_1);
      }
    }
    else {
      *(undefined1 *)(param_1 + 0x1294) = 0xe;
      FUN_1400bec2c();
    }
  }
  else {
    if (DAT_14040a878 < 179.096) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    *(undefined1 *)(param_1 + 0x1294) = 0;
    FUN_1400bf0d4();
  }
  return;
}

