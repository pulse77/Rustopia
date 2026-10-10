
void FUN_1400b82a4(longlong param_1)

{
  undefined4 uVar1;
  
  *(undefined1 *)(param_1 + 0x1294) = 9;
  *(undefined1 *)(param_1 + 0x12d1) = 0;
  DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  *(undefined4 *)(param_1 + 0x12b8) = 0xbf800000;
  if (DAT_14040a878 < 129.903) {
    DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
  }
  *(undefined4 *)(param_1 + 0x12c0) = 0xbf800000;
  if (DAT_14040a878 < 87.719) {
    DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
  }
  uVar1 = FUN_14008c478(0,0x3f800000);
  *(undefined4 *)(param_1 + 0x129c) = uVar1;
  DAT_14040a878 = DAT_14040a878 + 8.0;
  return;
}


