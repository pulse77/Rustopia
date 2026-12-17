
undefined8 FUN_140c84100(longlong param_1,int param_2,longlong param_3,char param_4)

{
  byte bVar1;
  undefined8 uVar2;
  longlong lVar3;
  ulonglong uVar4;
  ulonglong uVar5;
  int iVar6;
  int iVar7;
  
  if ((param_3 != 0) && ((*(byte *)(param_3 + 0x52) & 0x80) != 0)) {
    return 1;
  }
  if ((param_4 != '\0') && (param_2 == *(int *)(param_1 + 0xc))) {
    return 1;
  }
  if ((0x23 < DAT_14228cb54) && (*(int *)(param_1 + 0xf8) != 0)) {
    iVar7 = -1;
    iVar6 = -1;
    uVar2 = FUN_140b3c030();
    lVar3 = FUN_140b3c390(uVar2);
    if (lVar3 != 0) {
      uVar2 = FUN_140b3c030();
      lVar3 = FUN_140b3c390(uVar2);
      iVar7 = *(int *)(lVar3 + 0x98);
      uVar2 = FUN_140b3c030();
      lVar3 = FUN_140b3c390(uVar2);
      iVar6 = *(int *)(lVar3 + 0xa4);
    }
    if (iVar7 == *(int *)(param_1 + 0xf8)) {
      bVar1 = *(byte *)(param_1 + 9);
      if ((bVar1 & 0x40) == 0) {
        if (((bVar1 & 0x80) != 0) && (iVar6 - 1U < 2)) {
          return 1;
        }
      }
      else if (((bVar1 & 0x80) != 0) || (iVar6 == 2)) {
        return 1;
      }
    }
  }
  uVar4 = 0;
  uVar5 = *(longlong *)(param_1 + 0xa0) - *(longlong *)(param_1 + 0x98) >> 2;
  if (uVar5 != 0) {
    do {
      if (*(int *)(*(longlong *)(param_1 + 0x98) + uVar4 * 4) == param_2) {
        return 1;
      }
      uVar4 = (ulonglong)((int)uVar4 + 1);
    } while (uVar4 < uVar5);
  }
  return 0;
}


