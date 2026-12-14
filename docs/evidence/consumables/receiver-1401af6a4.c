
void FUN_1401af6a4(longlong param_1,int *param_2)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int *piVar4;

  if (*param_2 == 0) {
    param_2[4] = 0;
    *param_2 = 5;
    if (*(longlong *)(param_2 + 0x10) != 0) {
      FUN_14000b018();
    }
  }
  piVar4 = param_2 + 0x12;
  iVar3 = param_2[4];
  DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
  if (*piVar4 == 0) {
    *piVar4 = 3;
    param_2[0x16] = 0;
    param_2[0x17] = 0;
    if (*(longlong *)(param_2 + 0x22) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0x22),piVar4);
    }
  }
  iVar1 = param_2[0x16];
  iVar2 = param_2[0x17];
  if ((*(longlong *)(param_1 + 0x130) != 0) && (iVar3 < 0x135)) {
    piVar4 = param_2 + 0x36;
    if (*piVar4 == 0) {
      param_2[0x3a] = 0;
      *piVar4 = 1;
      if (*(longlong *)(param_2 + 0x46) != 0) {
        FUN_14000b018(*(longlong *)(param_2 + 0x46),piVar4);
      }
    }
    piVar4 = param_2 + 0x24;
    if (*piVar4 == 0) {
      param_2[0x28] = 0;
      *piVar4 = 1;
      if (*(longlong *)(param_2 + 0x34) != 0) {
        FUN_14000b018(*(longlong *)(param_2 + 0x34),piVar4);
      }
    }
    FUN_14019a410(*(longlong *)(param_1 + 0x130) + 200,iVar3,iVar1,iVar2,param_2[0x28],param_2[0x3a]
                  ,0,0);
  }
  return;
}
