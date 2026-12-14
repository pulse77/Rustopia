void FUN_1401aa7cc(longlong param_1)

{
  undefined8 uVar1;
  undefined4 uVar2;

  DAT_14040b37c = DAT_14040b37c + 0x3e;
  if (*(int *)(param_1 + 0x224) == 0) {
    uVar1 = FUN_1400a2050();
    uVar2 = FUN_1400077e8(uVar1);
    uVar2 = FUN_140008a88(uVar2);
    *(undefined4 *)(param_1 + 0x224) = uVar2;
  }
  return;
}
