undefined8 FUN_1400efcb0(longlong param_1)
{
  ushort uVar1;
  longlong lVar2;
  ulonglong uVar3;
  undefined1 uVar4;
  lVar2 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
  uVar4 = 0;
  uVar3 = 0;
  if (lVar2 != 0) {
    uVar1 = *(ushort *)(lVar2 + 10);
    uVar3 = (ulonglong)uVar1;
    if ((((uVar1 == 0x622) || (uVar1 == 0x6ae)) || (uVar1 == 0x6b0)) || (uVar1 == 0x179c)) {
      uVar4 = 1;
    }
  }
  return CONCAT71((int7)(uVar3 >> 8),uVar4);
}
