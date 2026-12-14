
void FUN_14023dda8(longlong param_1)

{
  longlong lVar1;
  undefined8 uVar2;
  undefined4 local_18;
  undefined4 local_14;
  
  *(undefined4 *)(param_1 + 0x334) = 0;
  *(undefined4 *)(param_1 + 0x338) = 0;
  if (*(longlong *)(param_1 + 0x1c8) == 0) {
    lVar1 = FUN_1400a6e18();
    if (*(char *)(lVar1 + 0x1324) != '\0') {
      return;
    }
    FUN_140248100(param_1);
    FUN_1402478d4(param_1);
    DAT_14040b7b0 = DAT_14040b7b0 + 17584.4;
    FUN_140248644(param_1);
    if (DAT_14040b7b0 < 26.975) {
      DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
    }
  }
  else {
    DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7b0 + (int)DAT_14040b7a8);
    if (*(char *)(param_1 + 0x220) != '\0') {
      DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7b0 + (int)DAT_14040b7a8);
      uVar2 = FUN_1400a6e70();
      lVar1 = FUN_1401a9618(uVar2);
      if (lVar1 == 0) {
        return;
      }
      uVar2 = FUN_1400a6e70();
      lVar1 = FUN_1401a9618(uVar2);
      if (*(char *)(lVar1 + 0x222) == '\0') {
        uVar2 = FUN_1400a6e70();
        lVar1 = FUN_1401a9618(uVar2);
        if (*(char *)(lVar1 + 0x221) == '\0') {
          return;
        }
        if (*(char *)(param_1 + 0x222) != '\0') {
          return;
        }
      }
    }
  }
  local_18 = 0x3f800000;
  local_14 = 0x3f800000;
  uVar2 = FUN_1400f0780();
  FUN_1400d9d1c(uVar2,param_1,&local_18);
  DAT_14040b7ac = DAT_14040b7ac + 0x3b;
  FUN_14025484c(param_1);
  DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
  return;
}


