void FUN_1400c2338(longlong param_1)
{
  float *pfVar1;
  float fVar2;
  longlong lVar3;
  byte bVar4;
  float fVar5;
  float fVar6;
  bVar4 = *(byte *)(param_1 + 0x12d1) & 1;
  *(byte *)(param_1 + 0x12d1) = bVar4;
  *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) + *(float *)(param_1 + 0x1314);
  *(byte *)(param_1 + 0x12d0) = bVar4 + 0x1a;
  fVar6 = 290.0;
  if (*(char *)(param_1 + 0x12d2) == '\0') {
    DAT_14040a874 = DAT_14040a874 + 0x29;
    fVar6 = 300.0;
    if (DAT_14040a878 < 106.09) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
  }
  else {
    DAT_14040a874 = DAT_14040a874 + 0x62;
  }
  pfVar1 = (float *)(param_1 + 0x12c8);
  if ((*pfVar1 < 290.0) || (300.0 < *pfVar1)) {
    fVar5 = *(float *)(param_1 + 0x1314) * 600.0;
  }
  else {
    fVar5 = *(float *)(param_1 + 0x1314) * 20.0;
  }
  FUN_14008bba4(pfVar1,bVar4,fVar5);
  FUN_14008e514((float *)(param_1 + 0x12b4));
  FUN_14008e514((float *)(param_1 + 0x12bc));
  if ((fVar6 - 1.0 <= *pfVar1) && (*pfVar1 <= fVar6 + 1.0)) {
    *(char *)(param_1 + 0x12d2) = '\x01' - *(char *)(param_1 + 0x12d2);
  }
  fVar6 = *(float *)(param_1 + 0x12b4);
  if (fVar6 == *(float *)(param_1 + 0x12b8)) {
    if (*(float *)(param_1 + 0x12b8) == -2.0) {
      *(undefined4 *)(param_1 + 0x12b8) = 0x3f800000;
    }
    else {
      *(undefined4 *)(param_1 + 0x12b8) = 0xc0000000;
    }
  }
  *(undefined4 *)(param_1 + 0x12c0) = *(undefined4 *)(param_1 + 0x12b8);
  *(float *)(param_1 + 0x12bc) = fVar6;
  if (1.0 <= *(float *)(param_1 + 0x129c)) {
    *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) - 1.0;
    DAT_14040a878 = DAT_14040a878 + 7.0;
    *(char *)(param_1 + 0x12d1) = '\x01' - *(char *)(param_1 + 0x12d1);
    DAT_14040a878 = DAT_14040a878 + 2.0;
    bVar4 = *(byte *)(param_1 + 0x1265);
    fVar6 = *(float *)(param_1 + 0x1234);
    if (bVar4 == 0) {
      fVar5 = *(float *)(param_1 + 0x1230) + 16.0;
    }
    else {
      fVar5 = *(float *)(param_1 + 0x1230) + -16.0;
    }
    if (*(char *)(param_1 + 0x1266) == '\0') {
      fVar2 = *(float *)(param_1 + 0x133c);
      lVar3 = FUN_1401b4b9c();
      FUN_14019a410(lVar3 + 200,0x16,(float)(int)((uint)bVar4 * -2 + 1) * fVar2 + fVar5,
                    (fVar6 - 8.0) + *(float *)(param_1 + 0x1340),(float)*(byte *)(param_1 + 0x1265),
                    0,0,0);
    }
  }
  return;
}
