longlong FUN_14001dc6c(longlong param_1,undefined8 *param_2)

{
  ulonglong uVar1;
  int iVar2;
  longlong lVar3;
  undefined8 *_Buf1;
  undefined8 *_Buf2;
  longlong *plVar4;
  ulonglong uVar5;
  
  if (*(char *)(param_1 + 0x120) == '\0') {
    _Buf2 = (undefined8 *)(param_1 + 0x48);
    if (0xf < *(ulonglong *)(param_1 + 0x60)) {
      _Buf2 = (undefined8 *)*_Buf2;
    }
    _Buf1 = param_2;
    if (0xf < (ulonglong)param_2[3]) {
      _Buf1 = (undefined8 *)*param_2;
    }
    uVar1 = param_2[2];
    uVar5 = *(ulonglong *)(param_1 + 0x58);
    if (uVar1 < uVar5) {
      uVar5 = uVar1;
    }
    if ((((uVar5 == 0) || (iVar2 = memcmp(_Buf1,_Buf2,uVar5), iVar2 == 0)) &&
        (uVar5 = *(ulonglong *)(param_1 + 0x58), uVar5 <= uVar1)) && (uVar1 == uVar5)) {
      return param_1;
    }
    plVar4 = (longlong *)**(longlong **)(param_1 + 0x68);
    if (plVar4 != *(longlong **)(param_1 + 0x68)) {
      do {
        lVar3 = FUN_14001dc6c(plVar4[2],param_2);
        if (lVar3 != 0) {
          return lVar3;
        }
        plVar4 = (longlong *)*plVar4;
      } while (plVar4 != (longlong *)*(longlong *)(param_1 + 0x68));
    }
  }
  return 0;
}
