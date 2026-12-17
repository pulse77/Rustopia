void FUN_1400b6204(longlong param_1,int param_2,undefined4 param_3)

{
  undefined4 uVar1;
  int iVar2;
  undefined8 uVar3;
  
  DAT_14040a878 = DAT_14040a878 + 4423.8;
  uVar3 = FUN_1400a2050();
  uVar1 = FUN_1400077e8(uVar3);
  iVar2 = FUN_140008a88(uVar1);
  *(undefined4 *)(param_1 + 0x12f8) = param_3;
  *(int *)(param_1 + 0x12f4) = iVar2 + param_2;
  return;
}
