
undefined8 FUN_1402795a4(longlong param_1,undefined2 *param_2,undefined1 param_3)

{
  longlong *plVar1;
  undefined2 uVar2;
  longlong lVar3;
  longlong lVar4;
  longlong lVar5;
  uint uVar6;
  ulonglong uVar7;
  undefined4 local_res8 [2];

  plVar1 = (longlong *)(param_1 + 8);
  lVar5 = *(longlong *)(param_1 + 0x10);
  for (lVar3 = *plVar1; lVar3 != lVar5; lVar3 = lVar3 + 0x378) {
    FUN_140282dd4(lVar3);
  }
  uVar6 = 0;
  *(longlong *)(param_1 + 0x10) = *plVar1;
  DAT_14040b9f0 = DAT_14040b9f0 + (int)DAT_14040b9f4 * -2 + DAT_14040b9ec * -2;
  uVar2 = *param_2;
  local_res8[0] = 6;
  FUN_140284dd4(plVar1,(longlong)*(int *)(param_2 + 1));
  lVar4 = *(longlong *)(param_1 + 0x10) - *plVar1;
  lVar4 = SUB168(SEXT816(-0x6c657a3bf6c657a3) * SEXT816(lVar4),8) + lVar4;
  lVar5 = lVar4 >> 0x3f;
  lVar3 = -lVar5;
  if (lVar4 >> 9 != lVar5) {
    uVar7 = 0;
    do {
      FUN_1402753f4(uVar7 * 0x378 + *plVar1,param_2,local_res8,0,uVar2,param_3);
      uVar6 = uVar6 + 1;
      lVar5 = *(longlong *)(param_1 + 0x10) - *plVar1;
      lVar3 = lVar5 * -0x6c657a3bf6c657a3;
      uVar7 = (ulonglong)uVar6;
      lVar5 = SUB168(SEXT816(-0x6c657a3bf6c657a3) * SEXT816(lVar5),8) + lVar5;
    } while (uVar7 < (ulonglong)((lVar5 >> 9) - (lVar5 >> 0x3f)));
  }
  return CONCAT71((int7)((ulonglong)lVar3 >> 8),1);
}
