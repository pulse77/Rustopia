
undefined4 FUN_1402850c0(longlong param_1)

{
  undefined4 uVar1;

  if (*(ulonglong *)(param_1 + 0x18) < 4) {
    FUN_1400999a8("Bad packet length, ignoring message");
    DAT_14040bd24 = DAT_14040bd24 - ((int)DAT_14040bd20 + (int)DAT_14040bd28);
    uVar1 = 0;
  }
  else {
    uVar1 = **(undefined4 **)(param_1 + 0x10);
  }
  return uVar1;
}
