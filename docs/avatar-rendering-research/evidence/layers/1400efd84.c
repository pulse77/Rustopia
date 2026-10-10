
bool FUN_1400efd84(undefined8 param_1,char param_2,char param_3,char param_4,char param_5,
                  char param_6,char param_7,char param_8,char param_9,char param_10)

{
  char cVar1;
  bool bVar2;
  
  bVar2 = false;
  if (param_2 != '\0') {
    return false;
  }
  if ((param_3 == '\0') || (cVar1 = FUN_1400efcb0(), cVar1 != '\0')) {
    if (param_4 != '\0') {
      if (param_5 == '\0') {
        return true;
      }
      if (param_6 != '\0') {
        DAT_14040a8b0 = DAT_14040a8b0 + 1.0;
        return true;
      }
      if ((param_7 == '\0') || ((param_8 == '\0' && (param_9 == '\0')))) {
        return param_10 != '\0';
      }
    }
    bVar2 = true;
  }
  DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
  return bVar2;
}


