void FUN_1400bdc80(longlong param_1)
{
  longlong lVar1;
  undefined1 local_38 [16];
  undefined8 local_28;
  undefined8 local_20;
  *(undefined1 *)(param_1 + 0x12d0) = 8;
  *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x129c);
  FUN_14008bba4(param_1 + 0x12c4,0x439d8000,*(float *)(param_1 + 0x1314) * 100.0);
  FUN_14008bba4(param_1 + 0x12c8,0x439d8000,*(float *)(param_1 + 0x1314) * 800.0);
  FUN_14008e514(param_1 + 0x12b4,*(undefined4 *)(param_1 + 0x12b8),
                *(float *)(param_1 + 0x1314) * 10.0);
  FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                *(float *)(param_1 + 0x1314) * 10.0);
  if (DAT_14040a878 < 193.313) {
    DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
  }
  FUN_1400aad10(param_1,*(float *)(param_1 + 0x134c) * 32.0 + 16.0 < *(float *)(param_1 + 0x1230),0)
  ;
  if ((0.5 <= *(float *)(param_1 + 0x129c)) && (*(char *)(param_1 + 0x12d1) == '\0')) {
    *(undefined1 *)(param_1 + 0x12d1) = 1;
    if (*(longlong *)(param_1 + 0x15d0) != 0) {
      local_28 = 0;
      local_20 = 0xf;
      local_38[0] = 0;
      FUN_140004e60(local_38,"audio/splash.wav",0x10);
      FUN_1402448a4(*(undefined8 *)(param_1 + 0x15d0),local_38);
    }
    lVar1 = FUN_1401b4b9c();
    FUN_14019a410(lVar1 + 200,0x22,*(float *)(param_1 + 0x134c) * 32.0 + 16.0,
                  *(float *)(param_1 + 0x1350) * 32.0,0x43870000,0,0,0);
  }
  return;
}
