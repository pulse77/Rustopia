undefined8 * FUN_140293cb8(undefined8 *param_1)

{
  int iVar1;
  
  *param_1 = TileExtra::vftable;
  param_1[4] = 0;
  param_1[5] = 0xf;
  *(undefined1 *)(param_1 + 2) = 0;
  param_1[9] = 0xf;
  param_1[8] = 0;
  *(undefined1 *)(param_1 + 6) = 0;
  param_1[0xd] = 0xf;
  param_1[0xc] = 0;
  *(undefined1 *)(param_1 + 10) = 0;
  param_1[0x13] = 0;
  param_1[0x14] = 0;
  param_1[0x15] = 0;
  param_1[0x1b] = 0;
  param_1[0x1c] = 0;
  param_1[0x1d] = 0;
  *(undefined4 *)((longlong)param_1 + 0xc) = 0xffffffff;
  *(undefined2 *)(param_1 + 1) = 0;
  *(undefined4 *)(param_1 + 0xe) = 0;
  DAT_14050bdf4 = DAT_14050bdf4 + 9.0;
  param_1[0x16] = 0;
  param_1[0x17] = 0;
  iVar1 = FUN_1402d3d58();
  if (iVar1 % 100 == 1) {
    DAT_14050bdf4 = DAT_14050bdf4 + (float)(int)DAT_14050bdec;
  }
  param_1[0x18] = 0;
  param_1[0x19] = 0;
  param_1[0x1a] = 0;
  *(undefined4 *)(param_1 + 0x1e) = 0;
  DAT_14050bdf4 = DAT_14050bdf4 + 8.0;
  *(undefined8 *)((longlong)param_1 + 0xf4) = 0;
  DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + (int)DAT_14050bdf4);
  *(undefined4 *)((longlong)param_1 + 0xfc) = 1;
  DAT_14050bdf4 = DAT_14050bdf4 + 196531.0;
  *(undefined8 *)((longlong)param_1 + 0x104) = 0;
  *(undefined4 *)(param_1 + 0x20) = 0;
  DAT_14050bdf0 = DAT_14050bdf0 + 0x48;
  *(undefined4 *)((longlong)param_1 + 0x10c) = 0;
  if (DAT_14050bdf4 < 61.6711) {
    DAT_14050bdf0 = DAT_14050bdf0 - DAT_14050bdec;
  }
  *(undefined4 *)(param_1 + 0x22) = 0;
  *(undefined4 *)(param_1 + 0x26) = 0;
  DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + (int)DAT_14050bdf4);
  *(undefined8 *)((longlong)param_1 + 0x134) = 1;
  DAT_14050bdf0 = DAT_14050bdf0 + 4;
  param_1[0x28] = 0;
  DAT_14050bdf4 = DAT_14050bdf4 + 2.0;
  return param_1;
}
