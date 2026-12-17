void FUN_1400c2e54(longlong param_1)
{
  int iVar1;
  undefined4 uVar2;
  if ((10.0 < ABS(*(float *)(param_1 + 0x1238))) || (10.0 < ABS(*(float *)(param_1 + 0x123c)))) {
    iVar1 = FUN_1402d3d58();
    if (iVar1 % 100 == 0x61) {
      DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
    }
    FUN_1400c4fb4(param_1);
  }
  else {
    *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) + *(float *)(param_1 + 0x1314);
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    *(undefined1 *)(param_1 + 0x12d0) = 8;
    if (DAT_14040a878 < 129.994) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    FUN_14008bba4(param_1 + 0x12c8,0,*(float *)(param_1 + 0x1314) * 100.0);
    FUN_14008bba4(param_1 + 0x12c4,0x43870000,*(float *)(param_1 + 0x1314) * 300.0);
    FUN_14008e514(param_1 + 0x12b4,*(undefined4 *)(param_1 + 0x12b8),
                  *(undefined4 *)(param_1 + 0x1314));
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                  *(undefined4 *)(param_1 + 0x1314));
    iVar1 = FUN_1402d3d58();
    if (iVar1 % 100 == 0x16) {
      DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
    }
    *(undefined4 *)(param_1 + 0x12ac) = 0;
    uVar2 = FUN_140091658(500,(longlong)(*(float *)(param_1 + 0x129c) * 1000.0));
    *(undefined4 *)(param_1 + 0x12b0) = uVar2;
    if (3.0 <= *(float *)(param_1 + 0x129c)) {
      *(undefined4 *)(param_1 + 0x129c) = 0;
      DAT_14040a874 = DAT_14040a874 + 1;
      *(undefined1 *)(param_1 + 0x1294) = 0;
      return;
    }
  }
  return;
}
