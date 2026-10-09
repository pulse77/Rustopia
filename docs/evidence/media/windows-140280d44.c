
ulonglong FUN_140280d44(undefined8 *param_1,longlong *param_2)

{
  ulonglong *puVar1;
  longlong lVar2;
  ulonglong uVar3;
  int iVar4;
  ulonglong uVar5;
  undefined8 *_Buf1;
  longlong lVar6;
  undefined8 *_Buf2;
  longlong lVar7;
  ulonglong uVar8;
  uint uVar9;

  lVar2 = *param_2;
  uVar9 = 0;
  lVar6 = param_2[1] - lVar2;
  lVar6 = lVar6 / 0x12 + (lVar6 >> 0x3f);
  lVar7 = lVar6 >> 2;
  lVar6 = lVar6 >> 0x3f;
  uVar5 = -lVar6;
  uVar8 = lVar7 + uVar5;
  if (lVar7 != lVar6) {
    uVar3 = param_1[2];
    uVar5 = 0;
    do {
      _Buf1 = (undefined8 *)(lVar2 + (uVar5 * 9 + 4) * 8);
      _Buf2 = param_1;
      if (0xf < (ulonglong)param_1[3]) {
        _Buf2 = (undefined8 *)*param_1;
      }
      puVar1 = _Buf1 + 2;
      if (0xf < (ulonglong)_Buf1[3]) {
        _Buf1 = (undefined8 *)*_Buf1;
      }
      uVar5 = uVar3;
      if (*puVar1 < uVar3) {
        uVar5 = *puVar1;
      }
      if ((((uVar5 == 0) || (iVar4 = memcmp(_Buf1,_Buf2,uVar5), iVar4 == 0)) && (uVar3 <= *puVar1))
         && (*puVar1 == uVar3)) {
        return 1;
      }
      uVar9 = uVar9 + 1;
      uVar5 = (ulonglong)uVar9;
    } while (uVar5 < uVar8);
  }
  return uVar5 & 0xffffffffffffff00;
}
