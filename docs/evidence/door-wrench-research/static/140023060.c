
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

bool FUN_140023060(longlong param_1)

{
  int *piVar1;
  bool bVar2;
  undefined1 auStack_58 [32];
  undefined8 local_38;
  undefined1 local_30;
  undefined7 uStack_2f;
  undefined8 local_20;
  ulonglong local_18;
  ulonglong local_10;
  
  local_38 = 0xfffffffffffffffe;
  local_10 = DAT_1403fff60 ^ (ulonglong)auStack_58;
  if (param_1 == 0) {
    bVar2 = false;
  }
  else {
    local_18 = 0xf;
    local_20 = 0;
    local_30 = 0;
    FUN_140004e60(&local_30,"checked",7);
    piVar1 = (int *)FUN_14006a64c(param_1 + 0x88,&local_30);
    if (*piVar1 == 0) {
      *piVar1 = 5;
      piVar1[4] = 0;
      if (*(longlong *)(piVar1 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(piVar1 + 0x10),piVar1);
      }
    }
    bVar2 = piVar1[4] != 0;
    if (0xf < local_18) {
      FUN_140004184(CONCAT71(uStack_2f,local_30),local_18 + 1,1);
    }
  }
  return bVar2;
}


