
void FUN_14019c688(int *param_1)

{
  longlong lVar1;
  int iVar2;
  longlong lVar3;
  longlong lVar4;
  
  iVar2 = 0;
  DAT_14040b30c = DAT_14040b30c - ((int)DAT_14040b308 + (int)DAT_14040b310);
  if (0 < *param_1) {
    lVar3 = 0;
    lVar4 = 0;
    do {
      lVar1 = *(longlong *)(param_1 + 2);
      if ((*(int *)(lVar4 + 8 + lVar1) == 0xea) || (*(int *)(lVar4 + 8 + lVar1) == 0x10b)) {
        (**(code **)(*(longlong *)(lVar4 + lVar1) + 8))
                  ((longlong)iVar2 * 0x40 + lVar1,*(undefined8 *)(param_1 + 4));
      }
      lVar1 = *(longlong *)(param_1 + 6);
      if (((*(int *)(lVar3 + 0x1ac + lVar1) != 0) && (0.0 < *(float *)(lVar3 + 0x28 + lVar1))) &&
         (*(char *)(lVar3 + 0x18c + lVar1) != '\0')) {
        FUN_14019d950((longlong)iVar2 * 0x1f0 + lVar1,*(undefined8 *)(param_1 + 4));
      }
      iVar2 = iVar2 + 1;
      lVar4 = lVar4 + 0x40;
      lVar3 = lVar3 + 0x1f0;
    } while (iVar2 < *param_1);
  }
  return;
}

