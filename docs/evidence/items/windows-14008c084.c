
uint FUN_14008c084(byte *param_1,uint param_2)

{
  uint uVar1;
  byte bVar2;
  ulonglong uVar3;

  uVar3 = (ulonglong)param_2;
  if (param_1 != (byte *)0x0) {
    uVar1 = 0x55555555;
    if (param_2 == 0) {
      bVar2 = *param_1;
      while (bVar2 != 0) {
        uVar1 = uVar1 * 0x20 + (uVar1 >> 0x1b) + (uint)bVar2;
        param_1 = param_1 + 1;
        bVar2 = *param_1;
      }
    }
    else if (0 < (int)param_2) {
      do {
        bVar2 = *param_1;
        param_1 = param_1 + 1;
        uVar1 = uVar1 * 0x20 + (uVar1 >> 0x1b) + (uint)bVar2;
        uVar3 = uVar3 - 1;
      } while (uVar3 != 0);
    }
    return uVar1;
  }
  return 0;
}
