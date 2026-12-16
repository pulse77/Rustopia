
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1410940a0(undefined8 param_1,undefined8 *param_2)

{
  ulonglong *puVar1;
  longlong lVar2;
  longlong lVar3;
  longlong lVar4;
  undefined8 uVar5;
  undefined8 *puVar6;
  undefined8 uVar7;
  undefined8 uVar8;
  undefined4 uVar9;
  undefined *puStack_48;
  undefined8 uStack_40;
  undefined **ppuStack_10;
  
  FUN_140d3c930(0);
  puVar6 = param_2;
  if (0xf < (ulonglong)param_2[3]) {
    puVar6 = (undefined8 *)*param_2;
  }
  if ((((ulonglong)param_2[2] < 9) ||
      (lVar4 = param_2[2] + (longlong)puVar6,
      lVar2 = thunk_FUN_14172dfc0(puVar6,lVar4,&UNK_141d6a330,9), lVar2 == lVar4)) ||
     (lVar2 - (longlong)puVar6 == -1)) {
    lVar4 = _DAT_142215150;
    lVar2 = DAT_14242a870;
    if (DAT_14242a870 == 0) {
      lVar3 = FUN_14175de24(0x18);
      lVar4 = 0;
      lVar2 = 0;
      if (lVar3 != 0) {
        lVar4 = FUN_140d92ee0(lVar3);
        lVar2 = lVar4;
      }
    }
    DAT_14242a870 = lVar2;
    _DAT_142215150 = lVar4;
    uVar9 = 0;
    uVar8 = 0;
    uVar7 = 0;
    uVar5 = 0;
  }
  else {
    lVar4 = _DAT_142215150;
    lVar2 = DAT_14242a870;
    if (DAT_14242a870 == 0) {
      lVar3 = FUN_14175de24(0x18);
      lVar4 = 0;
      lVar2 = 0;
      if (lVar3 != 0) {
        lVar4 = FUN_140d92ee0(lVar3);
        lVar2 = lVar4;
      }
    }
    DAT_14242a870 = lVar2;
    _DAT_142215150 = lVar4;
    uVar9 = 0xff;
    uVar5 = 0xff;
    uVar8 = 0xff;
    uVar7 = 0xff;
  }
  FUN_140d93bb0(DAT_14242a870,uVar5,uVar7,uVar8,uVar9);
  puVar1 = param_2 + 2;
  if (0xf < (ulonglong)param_2[3]) {
    param_2 = (undefined8 *)*param_2;
  }
  if (((7 < *puVar1) &&
      (lVar4 = *puVar1 + (longlong)param_2,
      lVar2 = thunk_FUN_14172dfc0(param_2,lVar4,&UNK_141d67b80,8), lVar2 != lVar4)) &&
     (lVar2 - (longlong)param_2 != -1)) {
    FUN_1411d8ef0();
    lVar4 = _DAT_142215150;
    lVar2 = DAT_14242a870;
    if (DAT_14242a870 == 0) {
      lVar3 = FUN_14175de24(0x18);
      lVar4 = 0;
      lVar2 = 0;
      if (lVar3 != 0) {
        lVar4 = FUN_140d92ee0(lVar3);
        lVar2 = lVar4;
      }
    }
    DAT_14242a870 = lVar2;
    _DAT_142215150 = lVar4;
    puStack_48 = &UNK_141d6a418;
    ppuStack_10 = &puStack_48;
    uStack_40 = param_1;
    FUN_140d93b00(DAT_14242a870,&puStack_48);
  }
  return;
}

