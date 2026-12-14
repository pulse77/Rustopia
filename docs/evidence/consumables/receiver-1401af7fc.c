
void FUN_1401af7fc(longlong param_1,int *param_2)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int *piVar4;
  int local_38;
  int local_34;

  if (*param_2 == 0) {
    param_2[4] = 0;
    *param_2 = 5;
    if (*(longlong *)(param_2 + 0x10) != 0) {
      FUN_14000b018();
    }
  }
  iVar3 = param_2[4];
  piVar4 = param_2 + 0x12;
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
  piVar4 = param_2 + 0x36;
  if (*piVar4 == 0) {
    param_2[0x3a] = 0;
    *piVar4 = 1;
    if (*(longlong *)(param_2 + 0x46) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0x46),piVar4);
    }
  }
  if ((*(longlong *)(param_1 + 0x130) != 0) && (iVar3 < 0x103)) {
    local_38 = iVar1;
    local_34 = iVar2;
    iVar3 = FUN_14019c228(*(longlong *)(param_1 + 0x130) + 200,iVar3,&local_38,0,
                          (float)param_2[0x3a] != 0.0);
    piVar4 = param_2 + 0x24;
    if (*piVar4 == 0) {
      param_2[0x28] = 0;
      *piVar4 = 1;
      if (*(longlong *)(param_2 + 0x34) != 0) {
        FUN_14000b018(*(longlong *)(param_2 + 0x34),piVar4);
      }
    }
    *(int *)((longlong)iVar3 * 0x1c8 + 0x14 + *(longlong *)(*(longlong *)(param_1 + 0x130) + 0xe8))
         = param_2[0x28];
  }
  return;
}
