
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1402c4d2c(void)

{
  ulonglong uVar1;
  int iVar2;
  uint uVar3;
  longlong lVar4;
  longlong lVar5;
  undefined8 local_30;
  undefined8 uStack_28;
  undefined8 local_20;

  lVar5 = DAT_14050beb8;
  DAT_14050bea8 = DAT_14050bea8 + 91733.5;
  for (lVar4 = DAT_14050beb0; lVar4 != lVar5; lVar4 = lVar4 + 0x48) {
    FUN_140088734(lVar4);
  }
  iVar2 = 0;
  DAT_14050beb8 = DAT_14050beb0;
  lVar4 = FUN_1400a20d8();
  lVar4 = *(longlong *)(lVar4 + 0x10) - *(longlong *)(lVar4 + 8);
  lVar4 = SUB168(SEXT816(-0x6c657a3bf6c657a3) * SEXT816(lVar4),8) + lVar4;
  if (0 < (int)(lVar4 >> 9) - (int)(lVar4 >> 0x3f)) {
    do {
      lVar4 = FUN_1400a20d8();
      FUN_140275e38((longlong)iVar2 * 0x378 + *(longlong *)(lVar4 + 8),&DAT_14050beb0);
      iVar2 = iVar2 + 1;
      lVar4 = FUN_1400a20d8();
      lVar4 = *(longlong *)(lVar4 + 0x10) - *(longlong *)(lVar4 + 8);
      lVar4 = SUB168(SEXT816(-0x6c657a3bf6c657a3) * SEXT816(lVar4),8) + lVar4;
    } while (iVar2 < (int)(lVar4 >> 9) - (int)(lVar4 >> 0x3f));
  }
  local_30 = 0;
  uStack_28 = 0;
  local_20 = 0;
  uVar3 = 0;
  lVar4 = DAT_14050beb8 - DAT_14050beb0 >> 0x3f;
  if ((DAT_14050beb8 - DAT_14050beb0) / 0x48 + lVar4 != lVar4) {
    uVar1 = 0;
    lVar4 = DAT_14050beb0;
    lVar5 = DAT_14050beb8;
    do {
      if (*(char *)(lVar4 + uVar1 * 0x48 + 0x40) != '\0') {
        if (DAT_14050bea8 < 170.794) {
          _DAT_14050bea4 = _DAT_14050bea4 - DAT_14050be99;
        }
        FUN_140284ad8(&local_30);
        lVar4 = DAT_14050beb0;
        lVar5 = DAT_14050beb8;
      }
      uVar3 = uVar3 + 1;
      uVar1 = (ulonglong)uVar3;
    } while (uVar1 < (ulonglong)((lVar5 - lVar4) / 0x48));
  }
  FUN_1402c66c8(&DAT_14050beb0,&local_30);
  DAT_14050be9c = (undefined4)((DAT_14050beb8 - DAT_14050beb0) / 0x48);
  FUN_1400999a8("We\'ll need to update %d files.");
  iVar2 = FUN_1402d3d58();
  if (iVar2 % 100 == 99) {
    DAT_14050bea8 = DAT_14050bea8 + (float)(int)DAT_14050be99;
  }
  FUN_1402c50f0();
  FUN_1402c698c(&local_30);
  return;
}
