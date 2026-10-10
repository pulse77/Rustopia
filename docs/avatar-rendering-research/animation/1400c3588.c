
void FUN_1400c3588(longlong param_1)

{
  undefined4 uVar1;
  
  if ((10.0 < ABS(*(float *)(param_1 + 0x1238))) || (10.0 < ABS(*(float *)(param_1 + 0x123c)))) {
    if (DAT_14040a878 < 88.4599) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    FUN_1400c4fb4();
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  }
  else {
    *(undefined1 *)(param_1 + 0x12d0) = 0x11;
    *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) + *(float *)(param_1 + 0x1314);
    DAT_14040a874 = DAT_14040a874 + 0x35;
    FUN_14008bba4(param_1 + 0x12c8,0,*(float *)(param_1 + 0x1314) * 100.0);
    FUN_14008bba4(param_1 + 0x12c4,0x43910000,*(float *)(param_1 + 0x1314) * 300.0);
    FUN_14008e514(param_1 + 0x12b4,*(undefined4 *)(param_1 + 0x12b8),
                  *(undefined4 *)(param_1 + 0x1314));
    FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                  *(undefined4 *)(param_1 + 0x1314));
    uVar1 = FUN_140091658(400,(longlong)(*(float *)(param_1 + 0x129c) * 1000.0));
    *(undefined4 *)(param_1 + 0x12ac) = uVar1;
    *(undefined4 *)(param_1 + 0x12b0) = 0;
    DAT_14040a878 = DAT_14040a878 + 224436.0;
    if (3.0 <= *(float *)(param_1 + 0x129c)) {
      *(undefined4 *)(param_1 + 0x129c) = 0;
      *(undefined1 *)(param_1 + 0x1294) = 0;
    }
  }
  return;
}


