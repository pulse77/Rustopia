void FUN_1400c1f1c(longlong param_1,ulonglong param_2)
{
  float *pfVar1;
  float fVar2;
  byte bVar3;
  longlong lVar4;
  uint uVar5;
  float fVar6;
  float fVar7;
  DAT_14040a878 = DAT_14040a878 + 124050.0;
  *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) + *(float *)(param_1 + 0x1314);
  DAT_14040a878 = DAT_14040a878 + 4.0;
  *(undefined1 *)(param_1 + 0x12d0) = 0x1c;
  DAT_14040a878 = DAT_14040a878 + 7.0;
  *(byte *)(param_1 + 0x12d1) = *(byte *)(param_1 + 0x12d1) & 1;
  if (*(char *)(param_1 + 0x12d2) == '\0') {
    uVar5 = (uint)DAT_14040a870;
    param_2 = (ulonglong)uVar5;
    fVar7 = 300.0;
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a878 + uVar5);
    if (DAT_14040a878 < 122.494) {
      DAT_14040a874 = DAT_14040a874 - uVar5;
    }
  }
  else {
    fVar7 = 290.0;
  }
  fVar6 = *(float *)(param_1 + 0x12c4);
  if ((fVar6 < 120.0) || (140.0 < fVar6)) {
    fVar6 = *(float *)(param_1 + 0x1314) * 600.0;
  }
  else {
    fVar6 = *(float *)(param_1 + 0x1314) * 20.0;
  }
  FUN_14008bba4((float *)(param_1 + 0x12c4),param_2,fVar6);
  pfVar1 = (float *)(param_1 + 0x12c8);
  FUN_14008bba4(pfVar1);
  fVar6 = (*pfVar1 - 295.0) / 5.0;
  *(float *)(param_1 + 0x12b0) = fVar6;
  if (-2.0 <= fVar6) {
    if (2.0 < fVar6) {
      *(undefined4 *)(param_1 + 0x12b0) = 0x40000000;
    }
  }
  else {
    *(undefined4 *)(param_1 + 0x12b0) = 0xc0000000;
  }
  fVar6 = (*pfVar1 - 295.0) / 10.0;
  *(float *)(param_1 + 0x12ac) = fVar6;
  if (-1.0 <= fVar6) {
    if (1.0 < fVar6) {
      *(undefined4 *)(param_1 + 0x12ac) = 0x3f800000;
    }
  }
  else {
    *(undefined4 *)(param_1 + 0x12ac) = 0xbf800000;
  }
  FUN_14008e514((float *)(param_1 + 0x12b4));
  FUN_14008e514((float *)(param_1 + 0x12bc));
  if ((fVar7 - 1.0 <= *pfVar1) && (*pfVar1 <= fVar7 + 1.0)) {
    *(char *)(param_1 + 0x12d2) = '\x01' - *(char *)(param_1 + 0x12d2);
  }
  fVar7 = *(float *)(param_1 + 0x12b4);
  if (fVar7 == *(float *)(param_1 + 0x12b8)) {
    if (*(float *)(param_1 + 0x12b8) == -2.0) {
      *(undefined4 *)(param_1 + 0x12b8) = 0x3f800000;
    }
    else {
      *(undefined4 *)(param_1 + 0x12b8) = 0xc0000000;
    }
  }
  *(undefined4 *)(param_1 + 0x12c0) = *(undefined4 *)(param_1 + 0x12b8);
  *(float *)(param_1 + 0x12bc) = fVar7;
  if (1.0 <= *(float *)(param_1 + 0x129c)) {
    DAT_14040a878 = DAT_14040a878 + 9.0;
    *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) - 1.0;
    DAT_14040a878 = DAT_14040a878 + 1.0;
    fVar7 = *(float *)(param_1 + 0x1234);
    *(char *)(param_1 + 0x12d1) = '\x01' - *(char *)(param_1 + 0x12d1);
    bVar3 = *(byte *)(param_1 + 0x1265);
    if (bVar3 == 0) {
      fVar6 = *(float *)(param_1 + 0x1230) + 16.0;
    }
    else {
      fVar6 = *(float *)(param_1 + 0x1230) + -16.0;
    }
    if (*(char *)(param_1 + 0x1266) == '\0') {
      fVar2 = *(float *)(param_1 + 0x133c);
      lVar4 = FUN_1401b4b9c();
      FUN_14019a410(lVar4 + 200,0x16,(float)(int)((uint)bVar3 * -2 + 1) * fVar2 + fVar6,
                    (fVar7 - 8.0) + *(float *)(param_1 + 0x1340),(float)*(byte *)(param_1 + 0x1265),
                    0,0,0);
    }
  }
  return;
}
