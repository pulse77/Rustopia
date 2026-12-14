bool FUN_1402929c4(longlong param_1,undefined8 param_2,longlong param_3)

{
  char cVar1;
  ulonglong uVar2;
  longlong lVar3;
  bool bVar4;
  
  bVar4 = false;
  lVar3 = *(longlong *)(param_1 + 0x28);
  if ((((lVar3 == 0) || (*(char *)(lVar3 + 8) != '\x03')) && (*(short *)(param_1 + 0x5c) == 0)) &&
     (*(longlong *)(param_3 + 0x138) == 0)) {
    bVar4 = true;
  }
  else if ((lVar3 == 0) || (*(char *)(lVar3 + 8) != '\x03')) {
    uVar2 = (ulonglong)*(ushort *)(param_1 + 0x5c);
    if (*(ushort *)(param_1 + 0x5c) == 0) {
      if (*(longlong *)(param_3 + 0x138) == 0) {
        uVar2 = 0;
      }
      else {
        uVar2 = (ulonglong)*(ushort *)(*(longlong *)(param_3 + 0x138) + 0xc);
      }
    }
    lVar3 = uVar2 * 0x80 + *(longlong *)(param_3 + 0x28);
    if (lVar3 == 0) {
      bVar4 = false;
    }
    else if ((*(longlong *)(lVar3 + 0x28) != 0) && (cVar1 = FUN_1402972f0(), cVar1 != '\0')) {
      bVar4 = true;
    }
  }
  else {
    cVar1 = FUN_1402972f0(lVar3,param_2,0);
    bVar4 = cVar1 != '\0';
  }
  return bVar4;
}
