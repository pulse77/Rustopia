
undefined8 FUN_1400efd04(undefined8 param_1,char param_2,char param_3,char param_4,char param_5)

{
  int iVar1;
  
  if (param_5 == '\0') {
    if (param_4 != '\0') {
      return 1;
    }
    if (param_2 == '\0') {
      return 1;
    }
    if (param_3 == '\0') {
      return 1;
    }
    iVar1 = FUN_1402d3d58();
    if (iVar1 % 100 == 0x25) {
      DAT_14040a8b0 = DAT_14040a8b0 + (float)(int)DAT_14040a8a8;
    }
  }
  else if ((param_2 == '\0') || (param_3 == '\0')) {
    return 1;
  }
  return 0;
}


