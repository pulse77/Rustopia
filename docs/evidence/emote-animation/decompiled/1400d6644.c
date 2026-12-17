void FUN_1400d6644(longlong param_1,char param_2,char param_3,char param_4)
{
  undefined8 uVar1;
  undefined4 uVar2;
  if ((param_3 == '\0') || (uVar2 = 0xce4, *(short *)(param_1 + 0x1a) != 0xce4)) {
    uVar2 = 0x1a7c;
    if ((*(short *)(param_1 + 0x16) == 0x1a7c) ||
       ((param_4 != '\0' && (uVar2 = 0xdb8, *(short *)(param_1 + 0x1c) == 0xdb8)))) {
      if (*(char *)(param_1 + 0x125e) != '\0') {
        return;
      }
      uVar1 = FUN_1401b4b9c();
      FUN_1402a9798(uVar1,*(undefined4 *)(param_1 + 0x1230),*(undefined4 *)(param_1 + 0x1234),uVar2)
      ;
      return;
    }
    uVar2 = 0x1df6;
    if (*(short *)(param_1 + 0x1c) != 0x1df6) {
      return;
    }
  }
  if (*(char *)(param_1 + 0x125e) == '\0') {
    uVar1 = FUN_1401b4b9c();
    FUN_1402a9798(uVar1,*(undefined4 *)(param_1 + 0x1230),*(undefined4 *)(param_1 + 0x1234),uVar2);
  }
  if (param_2 != '\0') {
    *(undefined1 *)(param_1 + 0x12d0) = 0x11;
  }
  return;
}
