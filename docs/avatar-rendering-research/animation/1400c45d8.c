
void FUN_1400c45d8(longlong param_1)

{
  float fVar1;
  
  DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  *(undefined1 *)(param_1 + 0x12d0) = 0x1e;
  if (DAT_14040a878 < 110.238) {
    DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
  }
  FUN_14008bba4(param_1 + 0x12c4,0xc1a00000,*(float *)(param_1 + 0x1314) * 60.0);
  FUN_14008bba4(param_1 + 0x12c8,0x41a00000,*(float *)(param_1 + 0x1314) * 60.0);
  FUN_14008e514(param_1 + 0x12b4,*(undefined4 *)(param_1 + 0x12b8),
                *(float *)(param_1 + 0x1314) * 10.0);
  FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                *(float *)(param_1 + 0x1314) * 10.0);
  fVar1 = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x129c);
  *(float *)(param_1 + 0x129c) = fVar1;
  if (1.0 <= fVar1) {
    *(undefined1 *)(param_1 + 0x1294) = 0;
  }
  if ((10.0 < ABS(*(float *)(param_1 + 0x1238))) || (10.0 < ABS(*(float *)(param_1 + 0x123c)))) {
    FUN_1400c4fb4(param_1);
    if (DAT_14040a878 < 53.2658) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
  }
  return;
}


