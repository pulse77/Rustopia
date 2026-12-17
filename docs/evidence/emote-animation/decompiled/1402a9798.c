void FUN_1402a9798(longlong param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4)
{
  undefined4 uVar1;
  int iVar2;
  undefined8 uVar3;
  *(undefined4 *)(param_1 + 0x2358) = param_2;
  *(undefined4 *)(param_1 + 0x235c) = param_3;
  *(undefined4 *)(param_1 + 0x2360) = param_4;
  uVar3 = FUN_1400a2050();
  uVar1 = FUN_1400077e8(uVar3);
  iVar2 = FUN_140008a88(uVar1);
  *(int *)(param_1 + 0x2374) = iVar2 + 0x5dc;
  return;
}
