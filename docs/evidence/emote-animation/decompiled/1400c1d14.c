void FUN_1400c1d14(longlong param_1)
{
  float *pfVar1;
  float fVar2;
  float fVar3;
  *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) + *(float *)(param_1 + 0x1314);
  if (DAT_14040a878 < 163.658) {
    DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
  }
  *(byte *)(param_1 + 0x12d1) = *(byte *)(param_1 + 0x12d1) & 1;
  fVar3 = 70.0;
  *(undefined1 *)(param_1 + 0x12d0) = 8;
  FUN_14008bba4(param_1 + 0x12c4,0x43a50000,*(float *)(param_1 + 0x1314) * 70.0);
  if (*(char *)(param_1 + 0x12d1) == '\0') {
    if (*(char *)(param_1 + 0x12d2) == '\0') {
      fVar3 = 135.0;
    }
    else {
      fVar3 = 160.0;
    }
  }
  else if (*(char *)(param_1 + 0x12d2) == '\0') {
    fVar3 = 45.0;
  }
  FUN_14008bba4((float *)(param_1 + 0x12c8),fVar3,*(float *)(param_1 + 0x1314) * 300.0);
  pfVar1 = (float *)(param_1 + 0x12b4);
  FUN_14008e514(pfVar1,*(undefined4 *)(param_1 + 0x12b8),*(float *)(param_1 + 0x1314) * 10.0);
  FUN_14008e514((float *)(param_1 + 0x12bc),*(undefined4 *)(param_1 + 0x12c0),
                *(float *)(param_1 + 0x1314) * 10.0);
  fVar2 = *(float *)(param_1 + 0x12c8);
  if ((fVar3 - 1.0 <= fVar2) && (fVar2 <= fVar3 + 1.0)) {
    *(char *)(param_1 + 0x12d2) = '\x01' - *(char *)(param_1 + 0x12d2);
  }
  if (*pfVar1 == *(float *)(param_1 + 0x12b8)) {
    DAT_14040a874 = DAT_14040a874 + 2;
    if (*(float *)(param_1 + 0x12b8) == -2.0) {
      *(undefined4 *)(param_1 + 0x12b8) = 0x3f800000;
    }
    else {
      *(undefined4 *)(param_1 + 0x12b8) = 0xc0000000;
    }
  }
  *(float *)(param_1 + 0x12bc) = *pfVar1;
  *(undefined4 *)(param_1 + 0x12c0) = *(undefined4 *)(param_1 + 0x12b8);
  if (1.0 <= *(float *)(param_1 + 0x129c)) {
    *(char *)(param_1 + 0x12d1) = '\x01' - *(char *)(param_1 + 0x12d1);
    *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) - 1.0;
  }
  return;
}
