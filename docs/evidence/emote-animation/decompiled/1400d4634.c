void FUN_1400d4634(longlong param_1,char param_2,char param_3,char param_4)
{
  char cVar1;
  undefined8 uVar2;
  char cVar3;
  longlong lVar4;
  int iVar5;
  cVar1 = *(char *)(param_1 + 0x1294);
  if (((param_2 == '\0') || (param_3 != '\0')) || (param_4 == '\0')) {
    if ((0.0 < *(float *)(param_1 + 0x16e8)) &&
       (*(undefined4 *)(param_1 + 0x16e8) = 0, cVar1 == '\b')) {
      *(undefined1 *)(param_1 + 0x1294) = 0;
    }
  }
  else {
    cVar3 = '\0';
    if ((cVar1 == '\0') || (*(float *)(param_1 + 0x16e8) != 0.0)) {
      uVar2 = FUN_1400a20d8();
      lVar4 = FUN_140278860(uVar2,0x189c);
      if (lVar4 == 0) {
        iVar5 = 0;
      }
      else {
        iVar5 = *(int *)(lVar4 + 0x350);
      }
      cVar3 = FUN_1400d4f3c(*(undefined8 *)(param_1 + 0x15d0),0,0x189c,1,8,(float)iVar5 * 32.0);
      if (cVar3 == '\0') {
        *(undefined1 *)(param_1 + 0x16ec) = 0;
      }
      FUN_1400d4754(param_1,cVar3,cVar1 == '\0');
    }
    FUN_1400d47a4(param_1,cVar3,cVar1);
    FUN_1400d49cc(param_1);
  }
  return;
}
