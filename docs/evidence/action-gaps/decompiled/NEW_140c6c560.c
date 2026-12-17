
int FUN_140c6c560(longlong param_1)

{
  int iVar1;
  undefined4 uVar2;
  uint uVar3;
  int iVar4;
  undefined8 uVar5;
  
  uVar5 = FUN_140991290();
  uVar2 = FUN_140df73c0(uVar5);
  uVar3 = FUN_140df76e0(uVar2);
  if (uVar3 < *(uint *)(param_1 + 0xa0)) {
    iVar1 = *(int *)(param_1 + 0xa0);
    uVar5 = FUN_140991290();
    uVar2 = FUN_140df73c0(uVar5);
    iVar4 = FUN_140df76e0(uVar2);
    return iVar1 - iVar4;
  }
  return 0;
}


