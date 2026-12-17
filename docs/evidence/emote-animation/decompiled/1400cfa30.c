void FUN_1400cfa30(longlong param_1)
{
  undefined4 uVar1;
  uint uVar2;
  undefined8 uVar3;
  if (*(int *)(param_1 + 0x16cc) != 0) {
    uVar3 = FUN_1400a2050();
    uVar1 = FUN_1400077e8(uVar3);
    uVar2 = FUN_140008a88(uVar1);
    if (*(uint *)(param_1 + 0x16cc) < uVar2) {
      *(undefined4 *)(param_1 + 0x16cc) = 0;
      *(undefined1 *)(param_1 + 0x1294) = 0;
      if (DAT_14040a878 < 144.625) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
    }
  }
  return;
}
