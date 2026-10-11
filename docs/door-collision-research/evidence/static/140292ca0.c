undefined2 FUN_140292ca0(longlong param_1)

{
  char cVar1;
  longlong lVar2;
  undefined8 uVar3;
  
  lVar2 = FUN_1401b4b9c();
  if (lVar2 != 0) {
    uVar3 = FUN_1401b4b9c();
    cVar1 = FUN_1402ac538(uVar3,param_1);
    if ((cVar1 != '\0') && (*(short *)(param_1 + 4) == 0)) {
      DAT_14050bde4 = DAT_14050bde4 + 1;
      return *(undefined2 *)(param_1 + 0x74);
    }
  }
  return *(undefined2 *)(param_1 + 4);
}
