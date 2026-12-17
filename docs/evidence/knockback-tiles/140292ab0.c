void FUN_140292ab0(longlong param_1,int param_2)

{
  undefined4 uVar1;
  int iVar2;
  undefined8 uVar3;
  
  uVar3 = FUN_1400a2050();
  uVar1 = FUN_1400077e8(uVar3);
  iVar2 = FUN_140008a88(uVar1);
  *(int *)(param_1 + 0x3c) = iVar2 + param_2;
  return;
}
