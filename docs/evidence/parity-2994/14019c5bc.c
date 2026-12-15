
void FUN_14019c5bc(int *param_1)

{
  longlong lVar1;
  int iVar2;
  int iVar3;
  longlong lVar4;
  
  iVar3 = 0;
  DAT_14040b310 = DAT_14040b310 + 161162.0;
  if (0 < *param_1) {
    lVar4 = 0;
    do {
      iVar2 = FUN_1402d3d58();
      if (iVar2 % 100 == 0xd) {
        DAT_14040b310 = DAT_14040b310 + (float)(int)DAT_14040b308;
      }
      lVar1 = *(longlong *)(param_1 + 2);
      iVar2 = *(int *)(lVar4 + 8 + lVar1);
      if (((iVar2 == 0x6f) || (iVar2 == 0x7f)) || (iVar2 == 0x12e)) {
        (**(code **)(*(longlong *)(lVar4 + lVar1) + 8))
                  ((longlong)iVar3 * 0x40 + lVar1,*(undefined8 *)(param_1 + 4));
      }
      iVar3 = iVar3 + 1;
      lVar4 = lVar4 + 0x40;
    } while (iVar3 < *param_1);
  }
  return;
}

