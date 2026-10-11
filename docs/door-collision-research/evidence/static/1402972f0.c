undefined8 FUN_1402972f0(longlong param_1,int param_2,longlong param_3)

{
  byte bVar1;
  undefined8 uVar2;
  longlong lVar3;
  int iVar4;
  int iVar5;
  ulonglong uVar6;
  
  uVar6 = 0;
  if ((param_3 != 0) && (*(char *)(param_3 + 8) < '\0')) {
    return 1;
  }
  if (param_2 == *(int *)(param_1 + 0xc)) {
    return 1;
  }
  if ((0x23 < DAT_1403fed70) && (*(int *)(param_1 + 0xf0) != 0)) {
    iVar4 = -1;
    DAT_14050bdf4 = DAT_14050bdf4 + 64091.5;
    DAT_14050bdf0 = DAT_14050bdf0 + 0x3e;
    iVar5 = -1;
    uVar2 = FUN_1400a6e70();
    lVar3 = FUN_1401a9618(uVar2);
    if (lVar3 != 0) {
      uVar2 = FUN_1400a6e70();
      lVar3 = FUN_1401a9618(uVar2);
      iVar4 = *(int *)(lVar3 + 0x164);
      uVar2 = FUN_1400a6e70();
      lVar3 = FUN_1401a9618(uVar2);
      iVar5 = *(int *)(lVar3 + 0x170);
    }
    if (iVar4 == *(int *)(param_1 + 0xf0)) {
      bVar1 = *(byte *)(param_1 + 9);
      if ((bVar1 & 0x40) == 0) {
        if (0x7f < bVar1) {
          if (iVar5 - 1U < 2) {
            return 1;
          }
          goto LAB_1402973cd;
        }
      }
      else if (0x7f < bVar1) {
        return 1;
      }
      if (((bVar1 & 0x40) != 0) && (iVar5 == 2)) {
        return 1;
      }
    }
  }
LAB_1402973cd:
  if (*(longlong *)(param_1 + 0xa0) - *(longlong *)(param_1 + 0x98) >> 2 != 0) {
    do {
      if (*(int *)(*(longlong *)(param_1 + 0x98) + uVar6 * 4) == param_2) {
        return 1;
      }
      uVar6 = (ulonglong)((int)uVar6 + 1);
    } while (uVar6 < (ulonglong)(*(longlong *)(param_1 + 0xa0) - *(longlong *)(param_1 + 0x98) >> 2)
            );
  }
  return 0;
}
