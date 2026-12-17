void FUN_1400b8894(longlong param_1)

{
  undefined4 uVar1;
  int iVar2;
  undefined8 uVar3;
  undefined1 local_28 [16];
  undefined8 local_18;
  undefined8 local_10;
  
  *(undefined1 *)(param_1 + 0x1294) = 0x13;
  *(undefined1 *)(param_1 + 0x12d1) = 0;
  *(undefined4 *)(param_1 + 0x12b8) = 0;
  DAT_14040a874 = DAT_14040a874 + 0xe;
  *(undefined4 *)(param_1 + 0x12c0) = 0;
  if (DAT_14040a878 < 101.614) {
    DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
  }
  *(undefined4 *)(param_1 + 0x129c) = 0;
  if ((*(float *)(param_1 + 0x1328) <= 0.0) && (*(longlong *)(param_1 + 0x15d0) != 0)) {
    local_18 = 0;
    local_28[0] = 0;
    local_10 = 0xf;
    FUN_140004e60(local_28,"audio/rock_hit.wav",0x12);
    FUN_1402448a4(*(undefined8 *)(param_1 + 0x15d0),local_28);
  }
  uVar3 = FUN_1400a2050();
  uVar1 = FUN_1400077e8(uVar3);
  iVar2 = FUN_140008a88(uVar1);
  *(undefined4 *)(param_1 + 0x1328) = 0x3dcccccd;
  *(int *)(param_1 + 0x16c0) = iVar2 + 100;
  return;
}
