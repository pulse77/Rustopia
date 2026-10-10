
void FUN_1400c4748(longlong param_1)

{
  float *pfVar1;
  longlong lVar2;
  undefined4 uVar3;
  float fVar4;
  uint uVar5;
  
  DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  fVar4 = *(float *)(param_1 + 0x12c8);
  *(undefined1 *)(param_1 + 0x12d0) = 0xc;
  if (*(char *)(param_1 + 0x12d1) == '\0') {
    uVar5 = 0x40a00000;
    if (fVar4 == 5.0) {
      *(undefined1 *)(param_1 + 0x12d1) = 1;
    }
  }
  else {
    uVar5 = 0xc0a00000;
    if (fVar4 == -5.0) {
      *(undefined1 *)(param_1 + 0x12d1) = 0;
    }
  }
  FUN_14008bba4(param_1 + 0x12c4,CONCAT44(0x80000000,uVar5 ^ 0x80000000),
                *(float *)(param_1 + 0x1314) * 120.0);
  FUN_14008bba4((float *)(param_1 + 0x12c8),uVar5,*(float *)(param_1 + 0x1314) * 120.0);
  pfVar1 = (float *)(param_1 + 0x12b4);
  FUN_14008e514(pfVar1,*(undefined4 *)(param_1 + 0x12b8),*(float *)(param_1 + 0x1314) * 10.0);
  FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                *(float *)(param_1 + 0x1314) * 10.0);
  uVar3 = FUN_14008c478(0xbf800000,0x3f800000);
  *(undefined4 *)(param_1 + 0x12ac) = uVar3;
  uVar3 = FUN_14008c478(0xbf800000,0x3f800000);
  *(undefined4 *)(param_1 + 0x12b0) = uVar3;
  fVar4 = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x129c);
  *(float *)(param_1 + 0x129c) = fVar4;
  if (2.0 <= fVar4) {
    *(undefined1 *)(param_1 + 0x1294) = 0;
  }
  FUN_14008e514(pfVar1,*(undefined4 *)(param_1 + 0x12b8),*(float *)(param_1 + 0x1314) * 35.0);
  FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                *(float *)(param_1 + 0x1314) * 35.0);
  if (*pfVar1 == *(float *)(param_1 + 0x12b8)) {
    if (*(float *)(param_1 + 0x12b8) == -2.0) {
      *(undefined4 *)(param_1 + 0x12b8) = 0x3f800000;
      if (DAT_14040a878 < 34.6272) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
      *(undefined4 *)(param_1 + 0x12c0) = 0xc0000000;
      lVar2 = FUN_1401b4b9c();
      uVar3 = FUN_14008c478(0,0x43b40000);
      FUN_14019a410(lVar2 + 200,0x14,*(float *)(param_1 + 0x1230) + 8.0,
                    *(undefined4 *)(param_1 + 0x1234),uVar3,0,0,0);
      DAT_14040a878 = DAT_14040a878 + 87715.0;
    }
    else {
      lVar2 = FUN_1401b4b9c();
      uVar3 = FUN_14008c478(0,0x43b40000);
      FUN_14019a410(lVar2 + 200,0x14,*(float *)(param_1 + 0x1230) - 8.0,
                    *(undefined4 *)(param_1 + 0x1234),uVar3,0,0,0);
      *(undefined4 *)(param_1 + 0x12b8) = 0xc0000000;
      if (DAT_14040a878 < 59.1811) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
      *(undefined4 *)(param_1 + 0x12c0) = 0x3f800000;
    }
  }
  *(float *)(param_1 + 0x12d8) = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x12d8);
  DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  if (0.5 < *(float *)(param_1 + 0x12d8)) {
    *(undefined4 *)(param_1 + 0x12d8) = 0x3f000000;
  }
  fVar4 = *(float *)(param_1 + 0x12d8);
  while (0.1 < fVar4) {
    *(float *)(param_1 + 0x12d8) = *(float *)(param_1 + 0x12d8) - 0.1;
    lVar2 = FUN_1401b4b9c();
    FUN_14019a410(lVar2 + 200,0x39,*(float *)(param_1 + 0x1230) - 10.0,
                  *(float *)(param_1 + 0x1234) - 24.0,0x43340000,0x41a00000,0,0);
    lVar2 = FUN_1401b4b9c();
    FUN_14019a410(lVar2 + 200,0x39,*(float *)(param_1 + 0x1230) + 10.0,
                  *(float *)(param_1 + 0x1234) - 24.0,0,0x41a00000,0,0);
    fVar4 = *(float *)(param_1 + 0x12d8);
  }
  if ((10.0 < ABS(*(float *)(param_1 + 0x1238))) || (10.0 < ABS(*(float *)(param_1 + 0x123c)))) {
    FUN_1400c4fb4(param_1);
  }
  return;
}


