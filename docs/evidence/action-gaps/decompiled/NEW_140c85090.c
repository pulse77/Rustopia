
undefined8 FUN_140c85090(longlong param_1,int param_2,longlong param_3)

{
  byte bVar1;
  bool bVar2;
  int iVar3;
  undefined8 uVar4;
  longlong lVar5;
  ulonglong uVar6;
  ulonglong uVar7;
  int iVar8;
  
  uVar4 = FUN_140b3c030();
  lVar5 = FUN_140b3c390(uVar4);
  if ((lVar5 != 0) && (*(char *)(lVar5 + 0x37e0) != '\0')) {
    lVar5 = FUN_140b3c030();
    iVar3 = FUN_14148ec40(*(undefined8 *)(lVar5 + 0x110));
    if (-1 < iVar3) {
      bVar2 = true;
      goto LAB_140c850e5;
    }
  }
  bVar2 = false;
LAB_140c850e5:
  if ((param_3 != 0) && ((*(byte *)(param_3 + 0x52) & 0x80) != 0)) {
    return 1;
  }
  if ((0x23 < DAT_14228cb54) && (*(int *)(param_1 + 0xf8) != 0)) {
    iVar3 = -1;
    iVar8 = -1;
    uVar4 = FUN_140b3c030();
    lVar5 = FUN_140b3c390(uVar4);
    if (lVar5 != 0) {
      uVar4 = FUN_140b3c030();
      lVar5 = FUN_140b3c390(uVar4);
      iVar3 = *(int *)(lVar5 + 0x98);
      uVar4 = FUN_140b3c030();
      lVar5 = FUN_140b3c390(uVar4);
      iVar8 = *(int *)(lVar5 + 0xa4);
    }
    if (iVar3 == *(int *)(param_1 + 0xf8)) {
      bVar1 = *(byte *)(param_1 + 9);
      if ((bVar1 & 0x40) == 0) {
        if (((bVar1 & 0x80) != 0) && (iVar8 - 1U < 2)) {
          return 1;
        }
      }
      else {
        if ((bVar1 & 0x80) != 0) {
          return 1;
        }
        if (iVar8 == 2) {
          return 1;
        }
      }
    }
  }
  uVar6 = 0;
  uVar7 = *(longlong *)(param_1 + 0xa0) - *(longlong *)(param_1 + 0x98) >> 2;
  if (uVar7 != 0) {
    do {
      if (*(int *)(*(longlong *)(param_1 + 0x98) + uVar6 * 4) == param_2) {
        return 1;
      }
      uVar6 = (ulonglong)((int)uVar6 + 1);
    } while (uVar6 < uVar7);
  }
  if (*(int *)(param_1 + 0x7c) != 1) {
    return 0;
  }
  if (!bVar2) {
    lVar5 = FUN_140b3c030();
    iVar3 = FUN_14148ec40(*(undefined8 *)(lVar5 + 0x110));
    if (param_2 != iVar3) {
      return 0;
    }
  }
  return 1;
}


