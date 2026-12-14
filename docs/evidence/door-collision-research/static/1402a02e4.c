void FUN_1402a02e4(longlong param_1)

{
  int iVar1;
  undefined8 uVar2;
  uint uVar3;
  uint uVar4;
  
  uVar3 = 0;
  if (0 < *(int *)(param_1 + 8)) {
    iVar1 = *(int *)(param_1 + 0xc);
    do {
      uVar4 = 0;
      if (0 < iVar1) {
        do {
          FUN_14028f87c((longlong)(int)(uVar4 * *(int *)(param_1 + 8) + uVar3) * 0x80 +
                        *(longlong *)(param_1 + 0x18),uVar3,uVar4,param_1);
          uVar2 = FUN_14029f354(param_1,uVar3 & 0xffff,uVar4 & 0xffff);
          FUN_1402a1fd0(param_1,uVar2);
          iVar1 = *(int *)(param_1 + 0xc);
          uVar4 = uVar4 + 1;
        } while ((int)uVar4 < iVar1);
      }
      uVar3 = uVar3 + 1;
    } while ((int)uVar3 < *(int *)(param_1 + 8));
  }
  return;
}
